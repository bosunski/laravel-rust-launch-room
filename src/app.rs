use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::inertia;
#[cfg(not(target_arch = "wasm32"))]
use laravel::model;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
#[cfg(not(target_arch = "wasm32"))]
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    let application = Application::configure();

    #[cfg(not(target_arch = "wasm32"))]
    let application = application
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        });

    let application = application.with_routing(|routing, _| {
        routing.web(routes::web::routes);
        routing.api(routes::api::routes);
        #[cfg(not(target_arch = "wasm32"))]
        routing.channels(routes::channels::routes);
        routing.health("/up");
    });

    application.with_middleware(|middleware, _| {
        middleware.web(|web| {
            web.append(inertia::middleware(HandleInertiaRequests))
                .append(example_middleware);
        });
    })
}

pub fn create() -> Application {
    configure().create()
}
