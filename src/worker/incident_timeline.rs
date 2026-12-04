use std::sync::Arc;

use laravel::config::database::ConnectionConfig;
use laravel::db::{Migrations, Migrator, connection, migrations};
use laravel::foundation::ApplicationBuilder;
use laravel_workers::database::do_connections;
use worker::{DurableObject, Env, Method, Request, Response, State, durable_object, send::SendWrapper};

use super::{configure, worker_error, worker_response};

pub const BINDING: &str = "INCIDENT_TIMELINES";
const CONNECTION: &str = "timeline";
const SCHEMA: &str = "schema-v1";

#[durable_object]
pub struct IncidentTimeline {
    state: Arc<SendWrapper<State>>,
    env: Env,
}

impl DurableObject for IncidentTimeline {
    fn new(state: State, env: Env) -> Self {
        Self {
            state: Arc::new(SendWrapper::new(state)),
            env,
        }
    }

    async fn fetch(&self, request: Request) -> worker::Result<Response> {
        let origin = request.url()?.origin().ascii_serialization();
        if request.method() == Method::Put && request.path() == "/initialize" {
            let app = self.application(&origin)?;
            let state = Arc::clone(&self.state);
            self.state
                .block_concurrency_while(async move { Ok(migrate(app, state).await) })
                .await??;
            return Response::empty().map(|response| response.with_status(204));
        }
        if self.state.storage().get::<bool>(SCHEMA).await?.is_none() {
            return Response::error("Incident not found.", 404);
        }

        worker_response(
            laravel_workers::fetch(self.application(&origin)?, request.try_into()?, self.env.clone()).await?,
        )
    }
}

impl IncidentTimeline {
    fn application(&self, origin: &str) -> worker::Result<ApplicationBuilder> {
        let state = Arc::clone(&self.state);
        Ok(configure(&self.env, origin)?
            .with_migrations(migrations!("incident-migrations"))
            .with_config(|config, _| {
                config
                    .database
                    .add_connection(CONNECTION, ConnectionConfig::new("do://timeline"));
            })
            .with_services(move |services| {
                services.instance(do_connections(CONNECTION.into(), move || state.storage()));
            }))
    }
}

async fn migrate(app: ApplicationBuilder, state: Arc<SendWrapper<State>>) -> worker::Result<()> {
    let app = app.try_create().map_err(worker_error)?;
    app.boot().await.map_err(worker_error)?;
    app.scope(async || {
        let migrations = laravel::resolve::<Migrations>().await?;
        Migrator::new(connection(CONNECTION)?, &migrations)
            .migrate(|_| {})
            .await?;
        Ok::<_, laravel::Error>(())
    })
    .await
    .map_err(worker_error)?;
    state.storage().put(SCHEMA, true).await
}
