use laravel::{Result, model::create, prelude::*, session::Session, validation::ValidRequest};

use crate::{
    actions::incidents::{notify, visible},
    models::TimelineEntry,
};

#[laravel::input(fills = TimelineEntry)]
#[validate(anyone)]
pub(crate) struct Entry {
    #[validate(required, max_length(1000))]
    text: String,
}

pub(crate) async fn store(
    Params(id): Params<String>,
    session: Session,
    input: ValidRequest<Entry>,
) -> Result<Redirect> {
    let incident = visible(&id, &session).await?;
    let (input, _) = input.into_parts();
    create!(TimelineEntry {
        id: laravel::str::uuid().to_string(),
        recorded_at: laravel::now().timestamp().as_millisecond(),
        ..input
    })
    .await?;
    notify(&incident.access_key).await;

    Ok(Redirect::to(format!("/incidents/{id}")).status(303))
}
