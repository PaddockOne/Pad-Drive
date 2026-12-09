use crate::{App, auth::Actor, error::Result, now};
use glassftp_shared::{Audit, Entry};
/// Attribution is valid only for the SFTP revision we observed after the write.
pub async fn enrich(a: &App, entry: &mut Entry) -> Result<()> {
    let audit = a
        .store
        .optional::<Audit>("audit", entry.path.as_str())
        .await?;
    entry.audit = audit.filter(|record| record.version == entry.version);
    Ok(())
}
pub async fn record(a: &App, entry: &Entry, actor: &Actor, created: bool) -> Result<()> {
    let old = if created {
        None
    } else {
        a.store
            .optional::<Audit>("audit", entry.path.as_str())
            .await?
    };
    let audit = Audit {
        created_by: if created {
            Some(actor.login.clone())
        } else {
            old.as_ref().and_then(|v| v.created_by.clone())
        },
        created_by_id: if created {
            Some(actor.id.clone())
        } else {
            old.as_ref().and_then(|v| v.created_by_id.clone())
        },
        created_at: if created {
            Some(now())
        } else {
            old.and_then(|v| v.created_at)
        },
        updated_by: Some(actor.login.clone()),
        updated_by_id: Some(actor.id.clone()),
        updated_at: now(),
        version: entry.version.clone(),
    };
    a.store.put("audit", entry.path.as_str(), &audit).await
}
