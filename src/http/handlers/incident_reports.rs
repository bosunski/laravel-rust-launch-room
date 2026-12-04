use laravel::{Result, prelude::*, session::Session, storage::FileResponse};

use crate::{
    actions::incidents::{notify, visible},
    models::{IncidentEvidence, TimelineEntry},
    worker::bindings::DISK,
};

pub(crate) async fn store(Params(id): Params<String>, session: Session) -> Result<Redirect> {
    let incident = visible(&id, &session).await?;
    if incident.state != "resolved" {
        return Err(laravel::abort_with(
            409,
            "Resolve the incident before exporting the report.",
        ));
    }

    let timeline = TimelineEntry::query()
        .order_by(TimelineEntry::recorded_at.asc())
        .order_by(TimelineEntry::id.asc())
        .limit(500)
        .get()
        .await?;
    let evidence = IncidentEvidence::query()
        .order_by(IncidentEvidence::uploaded_at.asc())
        .order_by(IncidentEvidence::id.asc())
        .limit(500)
        .get()
        .await?;
    let report = serde_json::json!({ "incident": incident, "timeline": timeline, "evidence": evidence });
    laravel::storage::disk(DISK)?
        .put(&format!("incidents/{id}/report.json"), report.to_string())
        .await?;

    notify(&incident.access_key).await;
    Ok(Redirect::to(format!("/incidents/{id}")).status(303))
}

pub(crate) async fn show(Params(id): Params<String>, session: Session) -> Result<FileResponse> {
    visible(&id, &session).await?;
    laravel::storage::disk(DISK)?.download(&format!("incidents/{id}/report.json"))
}
