use laravel::{Result, broadcast, session::Session};

use worker::{Env, Method, Request, RequestInit, send::SendFuture};

use crate::{
    models::Incident,
    worker::{binding_error, incident_timeline::BINDING},
};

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

pub async fn prepare_timeline(env: &Env, id: &str) -> Result<()> {
    let status = SendFuture::new(async {
        let timeline = env.durable_object(BINDING)?.get_by_name(id)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Put);
        let request = Request::new_with_init("https://incident-timeline.invalid/initialize", &init)?;
        Ok::<_, worker::Error>(timeline.fetch_with_request(request).await?.status_code())
    })
    .await
    .map_err(binding_error)?;
    if status != 204 {
        return Err(laravel::Error::msg(
            "Could not initialize the private incident timeline",
        ));
    }

    Ok(())
}
