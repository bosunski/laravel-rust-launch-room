use laravel::{
    Result,
    db::connection,
    inertia::{self, Page, props},
    model::{create, model},
    prelude::*,
    session::Session,
    storage::FileResponse,
    validation::ValidRequest,
};
use worker::{Env, send::SendFuture};

use crate::worker::{
    binding_error,
    lab::{CACHE, DATABASE, DISK},
    release_workflow::{self, PrepareRelease},
};

#[model(table = "lab_receipts", connection = "lab")]
pub(crate) struct Receipt {
    id: String,
    label: String,
    pub(crate) status: String,
    detail: String,
}

#[model(table = "lab_users", connection = "lab")]
#[derive(laravel::auth::Authenticatable)]
pub(crate) struct LabUser {
    id: uuid::Uuid,
    name: String,
    email: String,
    #[serde(skip)]
    password: laravel::hash::PasswordHash,
    #[serde(skip)]
    remember_token: Option<laravel::auth::RememberToken>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct DemoInput {
    #[validate(max_length(8192))]
    value: Option<String>,
    #[validate(max_length(16))]
    action: Option<String>,
}

const FEATURES: &[&str] = &[
    "routing",
    "inertia",
    "d1",
    "migrations",
    "sessions",
    "cache",
    "storage",
    "queues",
    "workflows",
    "scheduler",
    "broadcast",
    "http",
    "observability",
    "auth",
];

pub(crate) async fn index() -> Page {
    inertia::render("FeatureCatalog", props! {})
}

pub(crate) async fn show(
    Params(feature): Params<String>,
    session: Session,
    auth: laravel::auth::Auth<LabUser>,
    request: Request,
) -> Result<Page> {
    require_feature(&feature)?;
    let id = session.get::<String>(&receipt_key(&feature));
    let receipt = match id {
        Some(id) => find(&id).await?,
        None if feature == "scheduler" => find("cron").await?,
        _ => None,
    };
    let channel = if feature == "broadcast" {
        Some(channel(&session))
    } else {
        None
    };
    let cache = if feature == "cache" {
        let env = env(&request)?;
        let key = channel_key(&session);
        SendFuture::new(async {
            env.kv(CACHE)?
                .get(&key)
                .text()
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))
        })
        .await
        .map_err(binding_error)?
    } else {
        None
    };
    Ok(inertia::render(
        "Feature",
        props! {
            feature => feature,
            receipt => receipt,
            channel => channel,
            cachedValue => cache,
            visits => session.get::<i64>("lab_visits").unwrap_or(0),
            account => auth.user().await?.map(|user| user.name.clone()),
        },
    ))
}

pub(crate) async fn run(
    Params(feature): Params<String>,
    session: Session,
    auth: laravel::auth::Auth<LabUser>,
    input: ValidRequest<DemoInput>,
) -> Result<Redirect> {
    require_feature(&feature)?;
    let (input, request) = input.into_parts();
    let value = input
        .value
        .as_deref()
        .map(str::trim)
        .filter(|input| !input.is_empty())
        .unwrap_or("Release evidence");
    let action = input.action.as_deref().unwrap_or_default();
    let id = laravel::str::uuid().to_string();

    if feature == "workflows" && action == "approve" {
        let id = session
            .get::<String>(&receipt_key(&feature))
            .ok_or_else(|| laravel::abort(404))?;
        approve(&request, &id).await?;
        return Ok(to_feature(&feature));
    }

    match feature.as_str() {
        "routing" => {
            if value.len() > 120 {
                laravel::validation::invalid! { value => "Use 120 bytes or fewer." };
            }
            record(&id, "Typed route and request", "validated", value).await?;
        }
        "inertia" => {
            record(
                &id,
                "Inertia form submitted",
                "rendered",
                "The response carries Laravel props and uses the same React renderer on Workers.",
            )
            .await?
        }
        "d1" => {
            record(
                &id,
                value,
                "persisted",
                "The receipt was inserted with a Laravel model and read back with its query builder.",
            )
            .await?
        }
        "migrations" => {
            let count = connection(DATABASE)?
                .query("SELECT COUNT(*) FROM migrations")
                .scalar::<i64>()
                .await?
                .unwrap_or_default();
            record(
                &id,
                "Laravel migration ledger",
                "applied",
                &format!("{count} migration(s) recorded in D1."),
            )
            .await?;
        }
        "sessions" => {
            let visits = session.get::<i64>("lab_visits").unwrap_or(0);
            session.put("lab_visits", if action == "reset" { 0 } else { visits + 1 });
        }
        "auth" => {
            if action == "logout" {
                auth.logout().await?;
                session.invalidate()?;
            } else {
                if !(8..=72).contains(&value.len()) {
                    laravel::validation::invalid! { value => "Use a sample password of 8 to 72 bytes." };
                }
                let user_id = laravel::str::uuid();
                let email = format!("{user_id}@example.test");
                let password = laravel::hash::make(value).await?;
                create!(LabUser {
                    id: user_id,
                    name: "Demo member",
                    email: &email,
                    password
                })
                .await?;
                auth.attempt(&email, &laravel::hash::Password::from(value)).await?;
                record(
                    &id,
                    "Demo account signed in",
                    "signed in",
                    "The Laravel session guard verified the password hash and wrote the session to D1.",
                )
                .await?;
            }
        }
        "cache" => {
            let env = env(&request)?;
            let key = channel_key(&session);
            SendFuture::new(async {
                let cache = env.kv(CACHE)?;
                cache
                    .put(&key, value)
                    .map_err(kv_error)?
                    .expiration_ttl(600)
                    .execute()
                    .await
                    .map_err(kv_error)?;
                Ok::<_, worker::Error>(())
            })
            .await
            .map_err(binding_error)?;
            record(
                &id,
                "KV value saved",
                "cached",
                "The redirected Laravel request reads the value back from Workers KV.",
            )
            .await?;
        }
        "storage" => {
            let key = format!("evidence/{id}.txt");
            laravel::storage::disk(DISK)?.put(&key, value.to_owned()).await?;
            record(
                &id,
                "Evidence file",
                "stored",
                &format!("{} bytes written through the Laravel R2 disk.", value.len()),
            )
            .await?;
        }
        "queues" => {
            record(
                &id,
                "Prepare release summary",
                "queued",
                "Laravel dispatched a real job to Cloudflare Queues.",
            )
            .await?;
            PrepareRelease {
                id: id.clone(),
                retry: action == "retry",
                approval: false,
            }
            .dispatch()
            .await?;
        }
        "workflows" => {
            record(
                &id,
                "Release approval",
                "starting",
                "A Cloudflare Workflow will run the Laravel approval steps.",
            )
            .await?;
            release_workflow::start(env(&request)?, &id).await?;
        }
        "broadcast" => {
            broadcast(&channel(&session), value).await?;
            record(&id, "Laravel broadcast sent", "published", value).await?;
        }
        "http" => {
            let response = laravel::http::client::get("https://example.com/").await?;
            record(
                &id,
                "Laravel HTTP GET",
                &format!("HTTP {}", response.status().as_u16()),
                "The request used the Workers Fetch transport with a fixed HTTPS endpoint.",
            )
            .await?;
        }
        "observability" => {
            worker::console_log!(
                "{}",
                serde_json::json!({"event": "feature.observability", "requestId": id})
            );
            record(
                &id,
                "Workers log written",
                "logged",
                &format!("Search Worker logs for request ID {id}."),
            )
            .await?;
        }
        _ => return Err(laravel::abort(404)),
    }

    if !matches!(feature.as_str(), "sessions") && !(feature == "auth" && action == "logout") {
        session.put(&receipt_key(&feature), id);
    }
    Ok(to_feature(&feature))
}

pub(crate) async fn download(Params(feature): Params<String>, session: Session) -> Result<FileResponse> {
    let id = session
        .get::<String>(&receipt_key(&feature))
        .ok_or_else(|| laravel::abort(404))?;
    match feature.as_str() {
        "storage" => laravel::storage::disk(DISK)?.download(&format!("evidence/{id}.txt")),
        "workflows" => laravel::storage::disk(DISK)?.download(&format!("manifests/{id}.json")),
        _ => Err(laravel::abort(404)),
    }
}

pub(crate) async fn record(id: &str, label: &str, status: &str, detail: &str) -> Result<()> {
    create!(Receipt {
        id,
        label,
        status,
        detail
    })
    .await?;
    Ok(())
}

pub(crate) async fn find(id: &str) -> Result<Option<Receipt>> {
    Receipt::query().filter(Receipt::id.eq(id)).first().await
}

pub(crate) async fn approve(request: &Request, id: &str) -> Result<()> {
    let receipt = find(id).await?.ok_or_else(|| laravel::abort(404))?;
    if receipt.status != "waiting" {
        return Err(laravel::abort_with(
            409,
            "Wait until the workflow is awaiting approval.",
        ));
    }
    release_workflow::send_approval(env(request)?, id).await
}

pub(crate) fn env(request: &Request) -> Result<&Env> {
    request
        .extension::<Env>()
        .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))
}

pub(crate) async fn broadcast(channel: &str, value: &str) -> Result<()> {
    laravel::broadcast::private(format!("launch.{channel}"))
        .send_now("launch.updated", serde_json::json!({ "message": value }))
        .via("launch")
        .await
}

fn receipt_key(feature: &str) -> String {
    format!("feature.{feature}")
}

fn channel(session: &Session) -> String {
    if let Some(channel) = session.get::<String>("lab_channel") {
        return channel;
    }
    let channel = laravel::str::uuid().to_string();
    session.put("lab_channel", &channel);
    channel
}

fn channel_key(session: &Session) -> String {
    format!("lab/{}", channel(session))
}

fn to_feature(feature: &str) -> Redirect {
    Redirect::to(format!("/features/{feature}")).status(303)
}

fn require_feature(feature: &str) -> Result<()> {
    if FEATURES.contains(&feature) {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

fn kv_error(error: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(error.to_string())
}
