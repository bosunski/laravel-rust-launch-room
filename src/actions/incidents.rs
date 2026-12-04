use laravel::{
    Result, broadcast,
    db::{table, values},
    session::Session,
};

use crate::models::Incident;

pub const WORKSPACE: &str = "incident-workspace";

pub fn workspace(session: &Session) -> String {
    if let Some(id) = session.get::<String>(WORKSPACE) {
        return id;
    }

    let id = laravel::str::uuid().to_string();
    session.put(WORKSPACE, &id);
    id
}

pub async fn visible(id: &str, session: &Session) -> Result<Incident> {
    let workspace_id = session.get::<String>(WORKSPACE).unwrap_or_default();
    let joined = session.get::<String>("joined-incident").unwrap_or_default();
    Incident::query()
        .filter(Incident::id.eq(id) & (Incident::workspace_id.eq(workspace_id) | Incident::id.eq(joined)))
        .with(Incident::service)
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub async fn notify(access_key: &str) {
    if let Err(error) = broadcast::private(format!("launch.{access_key}"))
        .send_now("launch.updated", serde_json::json!({}))
        .via("launch")
        .await
    {
        worker::console_error!("Incident update broadcast failed: {error}");
    }
}

pub async fn record_opened() -> Result<()> {
    table("timeline_entries")
        .connection("timeline")
        .insert_or_ignore(values! {
            id: "opened",
            text: "Incident opened.",
            recorded_at: laravel::now().timestamp().as_millisecond(),
        })
        .await?;
    Ok(())
}
