use std::rc::Rc;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_workers::{WorkerBindings, database::D1Migrations};
use worker::{Context, Env, HttpRequest, MessageBatch, ScheduledEvent, event};

use super::configure;

pub const DATABASE: &str = "primary";
pub const DISK: &str = "evidence";
pub const CACHE: &str = "CACHE";
const QUEUE: &str = "work";
const INTERNAL_ORIGIN: &str = "https://incident-desk.invalid";

thread_local! {
    static MIGRATIONS: Rc<D1Migrations> = Rc::new(D1Migrations::new(DATABASE));
}

pub(super) fn services(app: ApplicationBuilder, env: &Env) -> worker::Result<ApplicationBuilder> {
    Ok(WorkerBindings::new(app, env)
        .d1(DATABASE, "LAB_DB")?
        .database_sessions(DATABASE)
        .r2_disk(DISK, "EVIDENCE", 64 * 1024)?
        .queue(QUEUE, "JOBS", env.var("JOBS_NAME")?.to_string())?
        .broadcast("launch", "LIVE", "launch.")?
        .finish())
}

pub(super) async fn boot(env: &Env, origin: &str) -> worker::Result<Application> {
    MIGRATIONS.with(Rc::clone).boot(configure(env, origin)?).await
}

pub(super) async fn ensure_schema(env: &Env, origin: &str) -> worker::Result<()> {
    MIGRATIONS.with(Rc::clone).ensure(|| configure(env, origin)).await
}

pub(super) async fn fetch(
    request: HttpRequest,
    env: Env,
    origin: &str,
) -> worker::Result<laravel::axum::response::Response> {
    let app = configure(&env, origin)?;
    MIGRATIONS.with(Rc::clone).fetch(app, request, env).await
}

#[event(queue)]
async fn queue(batch: MessageBatch<String>, env: Env, _: Context) -> worker::Result<()> {
    let app = configure(&env, INTERNAL_ORIGIN)?;
    MIGRATIONS.with(Rc::clone).consume(app, QUEUE, batch).await
}

laravel_workers::scheduled_event!(tick);

async fn tick(event: ScheduledEvent, env: Env) -> worker::Result<()> {
    let app = configure(&env, INTERNAL_ORIGIN)?;
    MIGRATIONS
        .with(Rc::clone)
        .scheduled(crate::app::with_schedule(app), event)
        .await
}
