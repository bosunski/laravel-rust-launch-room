use std::cell::Cell;

use laravel::config::{database::ConnectionConfig, queue::ConnectionConfig as QueueConfig};
use laravel::db::{Migrations, Migrator, default_connection, migrations};
use laravel::foundation::ApplicationBuilder;
use laravel::queue::QueueManager;
use laravel::storage::{Disk, StorageManager};
use laravel_workers::{
    database::d1_connections,
    queue::{WorkersQueue, process_batch},
    r2::R2Storage,
    schedule::ScheduledAt,
};
use wasm_bindgen::prelude::*;
use worker::{
    Context, Env, MessageBatch, ScheduledEvent, event, js_sys::Promise, wasm_bindgen_futures::future_to_promise,
};

use super::{configure, worker_error};

pub const DATABASE: &str = "lab";
pub const DISK: &str = "evidence";
const QUEUE: &str = "work";
pub const BUCKET: &str = "EVIDENCE";
pub const CACHE: &str = "CACHE";

thread_local! {
    static MIGRATED: Cell<bool> = const { Cell::new(false) };
}

pub fn services(app: ApplicationBuilder, env: &Env) -> worker::Result<ApplicationBuilder> {
    let jobs = env.queue("JOBS")?;
    let queue_name = env.var("JOBS_NAME")?.to_string();
    let driver_queue_name = queue_name.clone();
    let disk = Disk::from_driver(R2Storage::new(env.bucket(BUCKET)?, 64 * 1024));
    let bindings = env.clone();
    let live = laravel_workers::broadcast::DurableBroadcast::new(env.durable_object("LIVE")?, "launch.");
    let live = std::sync::Arc::new(live);
    Ok(app
        .with_config(move |config, _| {
            config
                .broadcasting
                .add_connection("launch", laravel::config::broadcasting::ConnectionConfig::Custom(live));
            config.database.default = DATABASE.into();
            config
                .database
                .add_connection(DATABASE, ConnectionConfig::new("d1://LAB_DB"));
            config
                .queue
                .add_connection(QUEUE, QueueConfig::custom(QUEUE).queue(queue_name));
        })
        .with_auth(|auth, _| {
            auth.session::<laravel::model::Users<crate::http::handlers::features::LabUser>>();
        })
        .with_services(move |services| {
            services.instance(d1_connections(bindings.clone()));
            services.instance(bindings);
            services.queue().extend(QUEUE, move |_, _| {
                let jobs = jobs.clone();
                let name = driver_queue_name.clone();
                async move { Ok(WorkersQueue::new(jobs, name)) }
            });
            let config = services.config();
            let storage = StorageManager::new(&config.filesystems, &config.app.base_path);
            storage.register(DISK, disk).expect("known disk name");
            services.instance(storage);
        }))
}

pub async fn ensure_schema(env: &Env) -> worker::Result<()> {
    if MIGRATED.get() {
        return Ok(());
    }

    let app = configure(env, "https://launch-room.invalid")?
        .with_migrations(migrations!("lab-migrations"))
        .try_create()
        .map_err(worker_error)?;
    app.boot().await.map_err(worker_error)?;
    app.scope(async || {
        let migrations = laravel::resolve::<Migrations>().await?;
        let db = default_connection()?;
        let migrator = Migrator::new(db, &migrations);
        if migrator.migrate(|_| {}).await.is_err() {
            // Another isolate can finish the initial batch between the read and the write.
            migrator.migrate(|_| {}).await?;
        }
        Ok::<_, laravel::Error>(())
    })
    .await
    .map_err(worker_error)?;
    MIGRATED.set(true);
    Ok(())
}

#[event(queue)]
async fn queue(batch: MessageBatch<String>, env: Env, _: Context) -> worker::Result<()> {
    ensure_schema(&env).await?;
    let app = configure(&env, "https://launch-room.invalid")?
        .try_create()
        .map_err(worker_error)?;
    app.boot().await.map_err(worker_error)?;
    app.scope(async || {
        let queue = laravel::resolve::<QueueManager>().await?;
        process_batch(&queue, QUEUE, batch).await
    })
    .await
    .map_err(worker_error)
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
    ensure_schema(&env).await?;
    let application = configure(&env, "https://launch-room.invalid")?.with_schedule(|schedule, _| {
        schedule.call(record_tick).name("launch-room:tick").cron("* * * * *");
    });
    laravel_workers::schedule::scheduled(application, event).await
}

async fn record_tick(at: laravel::container::Inject<ScheduledAt>) -> laravel::Result<()> {
    let stamp = at.0.to_string();
    let database = default_connection()?;
    database
        .query(
            "INSERT INTO lab_receipts (id, label, status, detail)
        VALUES ('cron', 'Laravel scheduled callback', 'ran', ?)
        ON CONFLICT(id) DO UPDATE SET detail = excluded.detail",
        )
        .bind(stamp)
        .statement()
        .await?;
    Ok(())
}
