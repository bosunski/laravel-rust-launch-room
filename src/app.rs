use laravel::Application;
use laravel::db::{Migrations, migrations};
use laravel::foundation::ApplicationBuilder;
use laravel::inertia;
use laravel::model;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::IncidentUser;
use crate::routes;

pub(crate) fn migration_catalog() -> Migrations {
    #[cfg(target_arch = "wasm32")]
    let catalog = migrations!("../database/migrations");
    #[cfg(not(target_arch = "wasm32"))]
    let catalog = migrations!("database/migrations");

    catalog
}

pub fn configure() -> ApplicationBuilder {
    let application = Application::configure()
        .with_migrations(migration_catalog())
        .with_auth(|auth, _| {
            auth.session::<model::Users<IncidentUser>>();
        });

    #[cfg(target_arch = "wasm32")]
    let application = application.with_config(|config, _| {
        config.session.encrypt = true;
    });

    #[cfg(not(target_arch = "wasm32"))]
    let application = application.with_schema(laravel::db::schema!("database/schema"));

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

#[cfg(target_arch = "wasm32")]
pub(crate) fn with_schedule(application: ApplicationBuilder) -> ApplicationBuilder {
    application.with_schedule(|schedule, _| {
        schedule
            .call(crate::actions::incident_reminders::send)
            .name("incidents:remind")
            .cron("* * * * *");
    })
}

pub fn create() -> Application {
    configure().create()
}
