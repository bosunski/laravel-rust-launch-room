use laravel::inertia::{self, Page, props};
use laravel::model::model;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use laravel::{Result, db::default_connection};
use worker::{Env, Method, Request as WorkerRequest, RequestInit};

use crate::worker::{binding_error, room::BINDING};

#[model(table = "rooms")]
struct Room {
    id: String,
    title: String,
}

#[model(table = "checks")]
struct Check {
    id: String,
    title: String,
    stage: String,
    complete: i64,
    position: i64,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct RoomInput {
    #[validate(required, max_length(72))]
    title: String,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct CheckInput {
    #[validate(required, max_length(120))]
    title: String,
    #[validate(required, max_length(12))]
    stage: String,
}

pub(crate) async fn home() -> Page {
    inertia::render("Launch", props! {})
}

pub(crate) async fn create(input: ValidRequest<RoomInput>) -> Result<Redirect> {
    let (input, request) = input.into_parts();
    let title = input.title.trim();
    if title.is_empty() {
        invalid! { title => "Enter a release name." };
    }

    let env = request
        .extension::<Env>()
        .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))?;
    let id = laravel::str::uuid().to_string();
    let status = worker::send::SendFuture::new(async {
        let room = env.durable_object(BINDING)?.get_by_name(&id)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Put).with_body(Some(title.into()));
        init.headers
            .set("x-launch-origin", laravel::config().app.url.as_str())?;
        let initialize = WorkerRequest::new_with_init("https://launch-room.internal/initialize", &init)?;
        Ok::<_, worker::Error>(room.fetch_with_request(initialize).await?.status_code())
    })
    .await
    .map_err(binding_error)?;
    if status != 204 {
        return Err(laravel::Error::msg("Could not initialize the launch room"));
    }

    Ok(Redirect::to(format!("/rooms/{id}")).status(303))
}

pub(crate) async fn show(Params(id): Params<String>) -> Result<Page> {
    let room = Room::query().first().await?.ok_or_else(|| laravel::abort(404))?;
    let checks = Check::query().order_by(Check::position.asc()).get().await?;
    Ok(inertia::render(
        "Room",
        props! { id => id, title => room.title, checks => checks },
    ))
}

pub(crate) async fn add(Params(id): Params<String>, input: ValidRequest<CheckInput>) -> Result<Redirect> {
    let (input, _) = input.into_parts();
    let title = input.title.trim();
    if title.is_empty() {
        invalid! { title => "Enter a checklist item." };
    }
    if !matches!(input.stage.as_str(), "build" | "verify" | "release") {
        invalid! { stage => "Choose a launch stage." };
    }

    let changed = default_connection()?
        .query(
            "INSERT INTO checks (id, title, stage, position)
                SELECT ?, ?, ?, coalesce(max(position), 0) + 1
                FROM checks HAVING count(*) < 40",
        )
        .bind(laravel::str::uuid().to_string())
        .bind(title)
        .bind(input.stage)
        .insert()
        .await?;
    if changed.rows_affected() == 0 {
        invalid! { title => "This room has reached its limit of 40 checklist items." };
    }

    Ok(Redirect::to(format!("/rooms/{id}")).status(303))
}

pub(crate) async fn update(Params((id, check, status)): Params<(String, String, String)>) -> Result<Redirect> {
    let complete = match status.as_str() {
        "complete" => 1,
        "reopen" => 0,
        _ => return Err(laravel::abort(404)),
    };
    let changed = Check::query()
        .filter(Check::id.eq(check.as_str()))
        .update()
        .complete(complete)
        .await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to(format!("/rooms/{id}")).status(303))
}
