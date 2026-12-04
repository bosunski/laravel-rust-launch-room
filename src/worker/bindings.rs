use std::rc::Rc;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_workers::{WorkerBindings, database::D1Migrations};
use wasm_bindgen::prelude::*;
use worker::{
    Context, Env, MessageBatch, ScheduledEvent, event, js_sys::Promise, wasm_bindgen_futures::future_to_promise,
};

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

#[event(queue)]
async fn queue(batch: MessageBatch<String>, env: Env, _: Context) -> worker::Result<()> {
    let app = boot(&env, INTERNAL_ORIGIN).await?;
    laravel_workers::queue::consume(&app, QUEUE, batch).await
}

#[wasm_bindgen]
pub fn scheduled(
    event: worker::worker_sys::ScheduledEvent,
    env: Env,
    _: worker::worker_sys::ScheduleContext,
) -> Promise {
    future_to_promise(async move {
        tick(event.into(), env)
            .await
            .map(|()| JsValue::UNDEFINED)
            .map_err(|error| JsError::new(&error.to_string()).into())
    })
}

async fn tick(event: ScheduledEvent, env: Env) -> worker::Result<()> {
    let application = configure(&env, INTERNAL_ORIGIN)?.with_schedule(|schedule, _| {
        schedule
            .call(crate::actions::incident_reminders::send)
            .name("incidents:remind")
            .cron("* * * * *");
    });
    MIGRATIONS.with(Rc::clone).scheduled(application, event).await
}
