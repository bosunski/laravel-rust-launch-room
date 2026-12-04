use laravel::{
    Result,
    db::connection,
    inertia::{self, Page, props},
    prelude::*,
    session::Session,
    validation::{ValidRequest, invalid},
};
use worker::{Env, send::SendFuture};

use crate::{
    actions::incidents::{WORKSPACE, notify, visible},
    models::StatusUpdate,
    worker::{
        binding_error,
        bindings::{CACHE, DATABASE},
    },
};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Publish {
    #[validate(required, max_length(700))]
    message: String,
    #[validate(required, max_length(16))]
    state: String,
}

pub(crate) async fn store(
    Params(id): Params<String>,
    session: Session,
    input: ValidRequest<Publish>,
) -> Result<Redirect> {
    let incident = visible(&id, &session).await?;
    if session.get::<String>(WORKSPACE).as_deref() != Some(&incident.workspace_id) {
        return Err(laravel::abort(404));
    }
    let (input, _) = input.into_parts();
    if !matches!(input.state.as_str(), "investigating" | "monitoring" | "resolved") {
        invalid! { state => "Choose an incident status." };
    }
    let database = connection(DATABASE)?;
    // D1 must commit the public update and state change together.
    let publish = database
        .query(
            "INSERT INTO status_updates (id, workspace_id, incident_id, service_name, message, state, published_at)
        SELECT ?, workspace_id, id, ?, ?, ?, ? FROM incidents WHERE id = ? AND state <> 'resolved'",
        )
        .bind(laravel::str::uuid().to_string())
        .bind(&incident.service.name)
        .bind(input.message)
        .bind(&input.state)
        .bind(laravel::now().timestamp().as_millisecond())
        .bind(&id);
    let transition = database
        .query("UPDATE incidents SET state = ? WHERE id = ? AND state <> 'resolved'")
        .bind(input.state)
        .bind(&id);
    let changes = database.execute_atomic_batch([publish, transition]).await?;
    if changes.first() != Some(&1) {
        return Err(laravel::abort_with(409, "This incident has already been resolved."));
    }

    notify(&incident.access_key).await;
    Ok(Redirect::to(format!("/incidents/{id}")).status(303))
}

pub(crate) async fn index(Params(workspace): Params<String>, request: Request) -> Result<Page> {
    if workspace.parse::<uuid::Uuid>().is_err() {
        return Err(laravel::abort(404));
    }

    let query = StatusUpdate::query()
        .filter(StatusUpdate::workspace_id.eq(workspace))
        .order_by(StatusUpdate::published_at.desc())
        .order_by(StatusUpdate::id.desc());
    let latest = query.clone().first().await?;
    let updates = match latest {
        Some(latest) => {
            let env = request
                .extension::<Env>()
                .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))?;
            let key = format!("status:{}", latest.id);
            let cached: Option<serde_json::Value> = SendFuture::new(async {
                env.kv(CACHE)?
                    .get(&key)
                    .json()
                    .await
                    .map_err(|error| worker::Error::RustError(error.to_string()))
            })
            .await
            .unwrap_or_else(|error| {
                worker::console_error!("Could not read the public status snapshot: {error}");
                None
            });

            if let Some(cached) = cached {
                cached
            } else {
                let updates = serde_json::to_value(query.limit(30).get().await?)?;
                let result = SendFuture::new(async {
                    env.kv(CACHE)?
                        .put(&key, updates.to_string())
                        .map_err(|error| worker::Error::RustError(error.to_string()))?
                        .expiration_ttl(600)
                        .execute()
                        .await
                        .map_err(|error| worker::Error::RustError(error.to_string()))
                })
                .await;
                if let Err(error) = result {
                    worker::console_error!("Could not cache the public status snapshot: {}", binding_error(error));
                }

                updates
            }
        }
        None => serde_json::json!([]),
    };

    Ok(inertia::render("Incidents/Status", props! { updates => updates }))
}
