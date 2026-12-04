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
    let origin = laravel_workers::starter::request_origin(&request)?;
    if let Some(id) = crate::routes::web::timeline_target(request.method(), request.uri().path()) {
        bindings::ensure_schema(&env, &origin).await?;
        return incident_timeline::IncidentTimeline::stub(&env, &id.to_string())?
            .fetch(request)
            .await;
    }

    bindings::fetch(request, env, &origin).await?.try_into()
}

pub(super) fn configure(env: &Env, origin: &str) -> worker::Result<laravel::foundation::ApplicationBuilder> {
    let app = laravel_workers::vite_views!(crate::configure(), "../resources/views");
    let app = laravel_workers::starter::configure(app, env, origin)?;
    bindings::services(app, env)
}

pub(crate) fn binding_error(error: worker::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
