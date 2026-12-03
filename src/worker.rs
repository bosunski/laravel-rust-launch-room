use std::collections::BTreeMap;

use laravel::{axum::response::Response, config::Env as LaravelEnv};
use minijinja::{Error, ErrorKind, Value};
use worker::{Context, Env, HttpRequest, event};

pub(crate) mod ssr;

#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _context: Context) -> worker::Result<Response> {
    let url = env.var("APP_URL")?.to_string();
    let ssr = env.var("INERTIA_SSR")?.to_string();
    let key = env.secret("APP_KEY")?.to_string();
    let application = crate::configure()
        .with_views(|views, _| {
            views
                .namespace("starter", laravel::embed!("../resources/views"))
                .minijinja(configure_vite);
        })
        .replace_env(LaravelEnv::from_iter([
            ("APP_ENV", "production"),
            ("APP_URL", url.as_str()),
            ("APP_KEY", key.as_str()),
            ("INERTIA_SSR", ssr.as_str()),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "cookie"),
            ("QUEUE_CONNECTION", "sync"),
        ]));
    laravel_workers::fetch(application, request, env).await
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
