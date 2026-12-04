use std::sync::Arc;

use laravel::{
    Result,
    config::database::ConnectionConfig,
    db::{Migrations, Migrator, default_connection, migrations},
};
use laravel_workers::database::do_connections;
use worker::{DurableObject, Env, Method, Request, Response, State, durable_object, send::SendWrapper};

use super::{configure, worker_error, worker_response};

pub const BINDING: &str = "ROOMS";
const INITIALIZED: &str = "initialized";

const CHECKS: [(&str, &str); 6] = [
    ("build", "Freeze the release scope"),
    ("build", "Build the release candidate"),
    ("verify", "Run the critical user journeys"),
    ("verify", "Verify the rollback plan"),
    ("release", "Publish the release notes"),
    ("release", "Confirm production health"),
];

#[durable_object]
pub struct LaunchRoom {
    state: Arc<SendWrapper<State>>,
    env: Env,
}

impl DurableObject for LaunchRoom {
    fn new(state: State, env: Env) -> Self {
        Self {
            state: Arc::new(SendWrapper::new(state)),
            env,
        }
    }

    async fn fetch(&self, mut request: Request) -> worker::Result<Response> {
        if request.method() == Method::Put && request.path() == "/initialize" {
            let origin = request
                .headers()
                .get("x-launch-origin")?
                .ok_or_else(|| worker::Error::RustError("Missing origin".into()))?;
            let title = request.text().await?;
            let room = Self {
                state: Arc::clone(&self.state),
                env: self.env.clone(),
            };
            self.state
                .block_concurrency_while(async move { Ok(room.initialize(&origin, title).await) })
                .await??;
            return Response::empty().map(|response| response.with_status(204));
        }

        if !self.initialized().await? {
            return Response::error("Launch room not found.", 404);
        }

        let origin = request.url()?.origin().ascii_serialization();
        let response =
            laravel_workers::fetch(self.application(&origin)?, request.try_into()?, self.env.clone()).await?;
        worker_response(response)
    }
}

impl LaunchRoom {
    async fn initialize(&self, origin: &str, title: String) -> worker::Result<()> {
        if self.initialized().await? {
            return Ok(());
        }
        let application = self.application(origin)?.try_create().map_err(worker_error)?;
        application.boot().await.map_err(worker_error)?;
        application
            .scope(async || initialize(title).await)
            .await
            .map_err(worker_error)?;
        self.state.storage().put(INITIALIZED, true).await
    }

    async fn initialized(&self) -> worker::Result<bool> {
        Ok(self.state.storage().get(INITIALIZED).await?.unwrap_or(false))
    }

    fn application(&self, origin: &str) -> worker::Result<laravel::foundation::ApplicationBuilder> {
        let state = Arc::clone(&self.state);
        Ok(configure(&self.env, origin)?
            .with_migrations(migrations!("room-migrations"))
            .with_config(|config, _| {
                config.database.default = "room".into();
                config
                    .database
                    .add_connection("room", ConnectionConfig::new("do://room"));
            })
            .with_services(move |services| {
                services.instance(do_connections("room".into(), move || state.storage()));
            }))
    }
}

async fn initialize(title: String) -> Result<()> {
    let database = default_connection()?;
    let migrations = laravel::resolve::<Migrations>().await?;
    Migrator::new(database.clone(), &migrations).migrate(|_| {}).await?;

    let room = database
        .query("INSERT INTO rooms (id, title) VALUES ('room', ?) ON CONFLICT(id) DO NOTHING")
        .bind(title);
    let checks = CHECKS.into_iter().zip(1_i64..).map(|((stage, title), position)| {
        database
            .query("INSERT INTO checks (id, title, stage, position) VALUES (?, ?, ?, ?) ON CONFLICT(id) DO NOTHING")
            .bind(format!("default-{position}"))
            .bind(title)
            .bind(stage)
            .bind(position)
    });
    database
        .execute_atomic_batch(std::iter::once(room).chain(checks))
        .await?;
    Ok(())
}
