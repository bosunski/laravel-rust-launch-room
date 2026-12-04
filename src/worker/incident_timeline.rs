use laravel::foundation::ApplicationBuilder;
use worker::Env;

use crate::actions::incidents;

laravel_workers::durable_object! {
    pub(crate) IncidentTimeline {
        binding: "INCIDENT_TIMELINES",
        connection: "timeline",
        migrations: crate::app::migration_catalog,
        configure: configure,
        rpc {
            #[wasm_bindgen(js_name = recordOpened)]
            async fn record_opened() -> laravel::Result<()> {
                incidents::record_opened().await
            }
        }
    }
}

fn configure(env: &Env, origin: &str) -> worker::Result<ApplicationBuilder> {
    Ok(super::application(env, origin)?.with_routing(|routing, _| {
        routing.web(crate::routes::timeline::serve);
    }))
}
