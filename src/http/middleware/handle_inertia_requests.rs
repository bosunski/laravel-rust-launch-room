use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn root_view(&self, page: &inertia::RootPage<'_>) -> laravel::Result<laravel::view::Html> {
        page.view("starter::app").render()
    }

    #[cfg(target_arch = "wasm32")]
    fn version(&self) -> Option<String> {
        Some(env!("VITE_ASSET_VERSION").into())
    }

    #[cfg(target_arch = "wasm32")]
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        if laravel::config().inertia.ssr {
            config.ssr(crate::worker::ssr::gateway())
        } else {
            config
        }
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
