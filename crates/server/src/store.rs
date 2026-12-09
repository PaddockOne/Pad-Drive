//! Small local journal. All SQLite work is off the async executor.
use crate::error::{Error, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
#[derive(Clone)]
pub struct Store(Arc<Mutex<Connection>>);
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let c = Connection::open(path).map_err(|_| Error::internal())?;
        c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS records(kind TEXT NOT NULL, id TEXT NOT NULL, value TEXT NOT NULL, PRIMARY KEY(kind,id));").map_err(|_| Error::internal())?;
        Ok(Self(Arc::new(Mutex::new(c))))
    }
    async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T> {
        let c = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let guard = c.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
            f(&guard)
        })
        .await
        .map_err(|_| Error::internal())?
        .map_err(|e| {
            tracing::error!(error = %e, "metadata_store");
            Error::internal()
        })
    }
    pub async fn optional<T: DeserializeOwned>(
        &self,
        kind: &'static str,
        id: &str,
    ) -> Result<Option<T>> {
        let id = id.to_owned();
        let json: Option<String> = self
            .run(move |c| {
                c.query_row(
                    "SELECT value FROM records WHERE kind=?1 AND id=?2",
                    params![kind, id],
                    |r| r.get(0),
                )
                .optional()
            })
            .await?;
        json.map(|s| serde_json::from_str(&s).map_err(|_| Error::internal()))
            .transpose()
    }
    /// Move every descendant in one SQLite transaction; literal prefixes preserve %, _ and Unicode names.
    pub async fn audit_tree(
        &self,
        from: &str,
        to: Option<&str>,
        actor: &crate::auth::Actor,
    ) -> Result<()> {
        let from = from.to_owned();
        let to = to.map(str::to_owned);
        let actor = actor.clone();
        self.run(move |c| {
            let tx=c.unchecked_transaction()?;
            let rows: Vec<(String,String)> = tx.prepare("SELECT id,value FROM records WHERE kind='audit'")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            for (id,value) in rows {
                if id!=from && !id.starts_with(&format!("{from}/")){continue;}
                tx.execute("DELETE FROM records WHERE kind='audit' AND id=?1",[&id])?;
                if let Some(to)=&to {
                    let mut audit:glassftp_shared::Audit=serde_json::from_str(&value).map_err(|_|rusqlite::Error::InvalidQuery)?;
                    audit.updated_by=Some(actor.login.clone());audit.updated_by_id=Some(actor.id.clone());audit.updated_at=crate::now();
                    let value=serde_json::to_string(&audit).map_err(|_|rusqlite::Error::InvalidQuery)?;
                    tx.execute("INSERT INTO records VALUES ('audit',?1,?2) ON CONFLICT(kind,id) DO UPDATE SET value=excluded.value",params![format!("{}{}",to,&id[from.len()..]),value])?;
                }
            }
            tx.commit()
        }).await
    }
    pub async fn put<T: Serialize>(&self, kind: &'static str, id: &str, value: &T) -> Result<()> {
        let id = id.to_owned();
        let json = serde_json::to_string(value).map_err(|_| Error::internal())?;
        self.run(move |c| { c.execute("INSERT INTO records VALUES (?1,?2,?3) ON CONFLICT(kind,id) DO UPDATE SET value=excluded.value", params![kind,id,json])?; Ok(()) }).await
    }
    pub async fn get<T: DeserializeOwned>(&self, kind: &'static str, id: &str) -> Result<T> {
        let id = id.to_owned();
        let json: Option<String> = self
            .run(move |c| {
                c.query_row(
                    "SELECT value FROM records WHERE kind=?1 AND id=?2",
                    params![kind, id],
                    |r| r.get(0),
                )
                .optional()
            })
            .await?;
        serde_json::from_str(&json.ok_or_else(Error::not_found)?).map_err(|_| Error::internal())
    }
    pub async fn list<T: DeserializeOwned>(&self, kind: &'static str) -> Result<Vec<T>> {
        let items: Vec<String> = self
            .run(move |c| {
                c.prepare("SELECT value FROM records WHERE kind=?1 ORDER BY id LIMIT 10001")?
                    .query_map([kind], |r| r.get(0))?
                    .collect()
            })
            .await?;
        if items.len() > 10000 {
            return Err(Error::bad(
                "Plus de 10 000 métadonnées : archivage administrateur requis",
            ));
        }
        items
            .iter()
            .map(|s| serde_json::from_str(s).map_err(|_| Error::internal()))
            .collect()
    }
    pub async fn delete(&self, kind: &'static str, id: &str) -> Result<()> {
        let id = id.to_owned();
        self.run(move |c| {
            c.execute(
                "DELETE FROM records WHERE kind=?1 AND id=?2",
                params![kind, id],
            )?;
            Ok(())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glassftp_shared::Audit;
    #[tokio::test]
    async fn audit_follows_tree_moves_trash_restore_and_purge() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("test.sqlite")).unwrap();
        let alice = crate::auth::Actor {
            id: "1".into(),
            login: "alice".into(),
        };
        let bob = crate::auth::Actor {
            id: "2".into(),
            login: "bob".into(),
        };
        let audit = Audit {
            created_by: Some(alice.login),
            created_by_id: Some(alice.id),
            created_at: Some(10),
            updated_by: None,
            updated_by_id: None,
            updated_at: 10,
            version: "v1".into(),
        };
        for path in ["/Équipe_%", "/Équipe_%/a.txt", "/Équipe_x/a.txt"] {
            store.put("audit", path, &audit).await.unwrap();
        }
        store
            .audit_tree("/Équipe_%", Some("/New"), &bob)
            .await
            .unwrap();
        assert!(
            store
                .optional::<Audit>("audit", "/Équipe_%/a.txt")
                .await
                .unwrap()
                .is_none()
        );
        let moved: Audit = store.get("audit", "/New/a.txt").await.unwrap();
        assert_eq!(moved.created_at, Some(10));
        assert_eq!(moved.updated_by.as_deref(), Some("bob"));
        assert!(
            store
                .optional::<Audit>("audit", "/Équipe_x/a.txt")
                .await
                .unwrap()
                .is_some()
        );
        store
            .audit_tree("/New", Some("trash/id"), &bob)
            .await
            .unwrap();
        store
            .audit_tree("trash/id", Some("/Restored"), &bob)
            .await
            .unwrap();
        assert_eq!(
            store
                .get::<Audit>("audit", "/Restored/a.txt")
                .await
                .unwrap()
                .created_by
                .as_deref(),
            Some("alice")
        );
        store.audit_tree("/Restored", None, &bob).await.unwrap();
        assert!(
            store
                .optional::<Audit>("audit", "/Restored/a.txt")
                .await
                .unwrap()
                .is_none()
        );
    }
}
