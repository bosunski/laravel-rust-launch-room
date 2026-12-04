use worker::{Context, Env, HttpRequest, Response, event};

use crate::workflows::incident_followup::IncidentFollowup;

pub(crate) mod bindings;
pub(crate) mod incident_timeline;

#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _context: Context) -> worker::Result<Response> {
    let origin = laravel_workers::starter::request_origin(&request)?;
    bindings::fetch(request, env, &origin).await?.try_into()
}

pub(super) fn configure(env: &Env, origin: &str) -> worker::Result<laravel::foundation::ApplicationBuilder> {
    let app = application(env, origin)?.with_routing(|routing, _| {
        routing.routes(crate::routes::timeline::mount);
        routing.routes(laravel_workers::workflow::register::<IncidentFollowup>);
    });
    Ok(app)
}

fn application(env: &Env, origin: &str) -> worker::Result<laravel::foundation::ApplicationBuilder> {
    let app = laravel_workers::vite_views!(crate::configure(), "../resources/views");
    let app = laravel_workers::starter::configure(app, env, origin)?;
    bindings::services(app, env)
}

pub(crate) fn binding_error(error: worker::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
