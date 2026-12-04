use crate::actions::incidents;

laravel_workers::durable_object! {
    pub(crate) IncidentTimeline {
        binding: "INCIDENT_TIMELINES",
        connection: "timeline",
        migrations: crate::app::migration_catalog,
        configure: super::configure,
        respond: super::worker_response,
        rpc {
            #[wasm_bindgen(js_name = recordOpened)]
            async fn record_opened() -> laravel::Result<()> {
                incidents::record_opened().await
            }
        }
    }
}
