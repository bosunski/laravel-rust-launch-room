use worker::{Context, Env, HttpRequest, Response, event};

pub(crate) mod bindings;
pub(crate) mod incident_timeline;
pub(crate) mod incident_workflow;

#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _context: Context) -> worker::Result<Response> {
    if let Some(invocation) = laravel_workers::workflow::Invocation::from_env(&env)? {
        let app = bindings::boot(&env, "https://workflow.internal").await?;
        return invocation.run(request, &app, incident_workflow::followup).await;
    }
    let incoming = worker::Request::try_from(request)?;
    let origin = incoming.url()?.origin().ascii_serialization();
    if let Some(id) = incoming
        .path()
        .strip_prefix("/incidents/")
        .and_then(|path| path.split('/').next())
        .and_then(|id| id.parse::<uuid::Uuid>().ok())
    {
        bindings::ensure_schema(&env, &origin).await?;
        return incident_timeline::IncidentTimeline::stub(&env, &id.to_string())?
            .fetch(incoming)
            .await;
    }

    worker_response(bindings::fetch(incoming.try_into()?, env, &origin).await?)
}

fn worker_response(mut response: laravel::axum::response::Response) -> worker::Result<Response> {
    use laravel::axum::http::HeaderValue;

    response
        .headers_mut()
        .insert("cache-control", HeaderValue::from_static("no-store"));
    response
        .headers_mut()
        .insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    response.try_into()
}

pub(super) fn configure(env: &Env, origin: &str) -> worker::Result<laravel::foundation::ApplicationBuilder> {
    let app = laravel_workers::vite_views!(crate::configure(), "../resources/views");
    let app = laravel_workers::starter::configure(app, env, origin)?
        .with_envs([("APP_NAME", "Incident Desk"), ("SESSION_ENCRYPT", "true")]);
    bindings::services(app, env)
}

pub(crate) fn binding_error(error: worker::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
