use std::collections::BTreeMap;

use laravel::config::Env as LaravelEnv;
use minijinja::{Error, ErrorKind, Value};
use worker::{Context, Env, HttpRequest, Response, event};

pub(crate) mod incident_timeline;
pub(crate) mod lab;
pub(crate) mod release_workflow;
pub(crate) mod room;
pub(crate) mod ssr;

#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _context: Context) -> worker::Result<Response> {
    if let Some(step) = release_workflow::step_binding(&env)? {
        return release_workflow::run(request, &env, step).await;
    }
    lab::ensure_schema(&env).await?;
    let incoming = worker::Request::try_from(request)?;
    let origin = incoming.url()?.origin().ascii_serialization();
    if let Some(id) = incoming
        .path()
        .strip_prefix("/incidents/")
        .and_then(|path| path.split('/').next())
        .and_then(|id| id.parse::<uuid::Uuid>().ok())
    {
        return env
            .durable_object(incident_timeline::BINDING)?
            .get_by_name(&id.to_string())?
            .fetch_with_request(incoming)
            .await;
    }
    if let Some(path) = incoming.path().strip_prefix("/rooms/") {
        let name = path.split('/').next().unwrap_or_default();
        return match uuid::Uuid::parse_str(name) {
            Ok(id) if id.get_version_num() == 4 && id.to_string() == name => {
                env.durable_object(room::BINDING)?
                    .get_by_name(name)?
                    .fetch_with_request(incoming)
                    .await
            }
            _ => Response::error("Launch room not found.", 404),
        };
    }

    worker_response(laravel_workers::fetch(configure(&env, &origin)?, incoming.try_into()?, env).await?)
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
    let key = env.secret("APP_KEY")?.to_string();
    lab::services(
        crate::configure()
            .with_views(|views, _| {
                views
                    .namespace("starter", laravel::embed!("../resources/views"))
                    .minijinja(configure_vite);
            })
            .replace_env(LaravelEnv::from_iter([
                ("APP_NAME", "Launch Room"),
                ("APP_ENV", "production"),
                ("APP_URL", origin),
                ("APP_KEY", key.as_str()),
                ("INERTIA_SSR", "true"),
                ("CACHE_STORE", "memory"),
                ("SESSION_DRIVER", "database"),
                ("SESSION_CONNECTION", lab::DATABASE),
                ("SESSION_ENCRYPT", "true"),
                ("QUEUE_CONNECTION", "work"),
            ])),
        env,
    )
}

pub(crate) fn binding_error(error: worker::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

fn worker_error(error: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(error.to_string())
}

// Workers have no application filesystem. Use the same Vite tags the native build would render.
fn configure_vite(environment: &mut minijinja::Environment<'static>) {
    let tags: BTreeMap<String, String> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/vite-tags.json")))
            .expect("the Worker build generates the Vite tags as JSON");
    environment.add_function("vite", move |app: String, page: String| {
        if app != "resources/js/app.tsx" {
            return Err(Error::new(
                ErrorKind::InvalidOperation,
                format!("unknown Vite entry {app}"),
            ));
        }
        tags.get(&page)
            .map(|tags| Value::from_safe_string(tags.clone()))
            .ok_or_else(|| Error::new(ErrorKind::InvalidOperation, format!("unknown Vite page {page}")))
    });
    environment.add_function("vite_react_refresh", || "");
}
