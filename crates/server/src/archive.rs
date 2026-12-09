use crate::{
    App,
    error::{Error, Result},
};
use async_zip::{Compression, ZipEntryBuilder, base::write::ZipFileWriter};
use axum::{
    Form,
    body::Body,
    extract::State,
    http::{HeaderName, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::{StreamExt, io::AsyncWriteExt, stream};
use glassftp_sftp::{Attrs, BLOCK, Connection, Flags};
use glassftp_shared::{FileKind, VPath};
use serde::Deserialize;
use std::{collections::HashSet, io, time::Duration};
use tokio::io::DuplexStream;
use tokio_util::{io::ReaderStream, task::AbortOnDropHandle};

pub const ROUTE: &str = "/api/v1/download/archive";
const MAX_FILES: usize = 200;

#[derive(Deserialize)]
pub struct Selection {
    paths: String,
}

pub async fn download(
    State(app): State<App>,
    Form(selection): Form<Selection>,
) -> Result<Response> {
    let paths: Vec<VPath> = serde_json::from_str(&selection.paths)
        .map_err(|_| Error::bad("Chemins de téléchargement invalides"))?;
    if !(1..=MAX_FILES).contains(&paths.len()) {
        return Err(Error::bad("Sélectionnez entre 1 et 200 fichiers"));
    }
    let mut seen = HashSet::new();
    let paths: Vec<_> = paths
        .into_iter()
        .filter(|path| seen.insert(path.clone()))
        .collect();
    let permit = app.transfers.clone().try_acquire_owned().map_err(|_| {
        Error(
            StatusCode::TOO_MANY_REQUESTS,
            "busy",
            "Transferts occupés ; réessayez".into(),
        )
    })?;
    let connection = app.pool.get().await?;
    for path in &paths {
        if connection.info(path).await?.kind != FileKind::File {
            return Err(Error::bad("Sélectionnez uniquement des fichiers"));
        }
    }

    let (writer, reader) = tokio::io::duplex(2 * BLOCK);
    let transfer = AbortOnDropHandle::new(tokio::spawn(async move {
        let _permit = permit;
        write_zip(&connection, writer, &paths).await?;
        connection.recycle();
        Ok::<(), io::Error>(())
    }));
    // An SFTP or ZIP failure after sending the headers must interrupt the HTTP download.
    let result =
        stream::once(async move { transfer.await.map_err(io::Error::other).and_then(|r| r) })
            .filter_map(|result| async { result.err().map(Err) });
    let body = Body::from_stream(ReaderStream::with_capacity(reader, BLOCK).chain(result));
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"PadDrive.zip\"",
            ),
            (HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        body,
    )
        .into_response())
}

async fn write_zip(
    connection: &Connection,
    writer: DuplexStream,
    paths: &[VPath],
) -> io::Result<()> {
    let mut zip = ZipFileWriter::with_tokio(writer);
    for path in paths {
        let remote = connection
            .resolve(path, false)
            .await
            .map_err(io::Error::other)?;
        let handle = connection
            .raw
            .open(remote, Flags::READ, Attrs::default())
            .await
            .map_err(io::Error::other)?
            .handle;
        let attrs = connection
            .raw
            .fstat(handle.clone())
            .await
            .map_err(io::Error::other)?
            .attrs;
        let size = attrs
            .size
            .filter(|_| attrs.file_type().is_file())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Le fichier SFTP a changé")
            })?;
        // The fixed prefix keeps virtual names such as `C:/file` relative on extraction.
        let name = format!("PadDrive{}", path.as_str());
        let entry = ZipEntryBuilder::new(name.into(), Compression::Stored).size(size, size);
        let mut entry = with_write_timeout(zip.write_entry_stream(entry)).await?;
        let mut offset = 0;
        while offset < size {
            let count = (size - offset).min(BLOCK as u64) as u32;
            let data = connection
                .raw
                .read(handle.clone(), offset, count)
                .await
                .map_err(io::Error::other)?
                .data;
            if data.is_empty() || data.len() > count as usize {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Lecture SFTP incomplète",
                ));
            }
            with_write_timeout(entry.write_all(&data)).await?;
            offset += data.len() as u64;
        }
        connection
            .raw
            .close(handle)
            .await
            .map_err(io::Error::other)?;
        with_write_timeout(entry.close()).await?;
    }
    with_write_timeout(zip.close()).await?;
    Ok(())
}

async fn with_write_timeout<T, E>(
    write: impl Future<Output = std::result::Result<T, E>>,
) -> io::Result<T>
where
    E: std::error::Error + Send + Sync + 'static,
{
    tokio::time::timeout(Duration::from_secs(60), write)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Téléchargement interrompu"))?
        .map_err(io::Error::other)
}
