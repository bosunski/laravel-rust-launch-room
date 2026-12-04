use laravel::{Result, prelude::*, session::Session};

use crate::{
    actions::incidents::{notify, visible},
    models::Incident,
    worker::incident_workflow::acknowledge,
};

pub(crate) async fn store(Params(id): Params<String>, session: Session, request: Request) -> Result<Redirect> {
    let incident = visible(&id, &session).await?;
    Incident::query()
        .filter(Incident::id.eq(id.as_str()) & Incident::state.ne("resolved") & Incident::attention.ne("acknowledged"))
        .update()
        .attention("acknowledged")
        .await?;

    let env = request
        .extension::<worker::Env>()
        .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))?;
    if incident.attention == "watching"
        && let Err(error) = acknowledge(env, &id).await
    {
        worker::console_error!("Could not signal acknowledgement: {error}");
    }

    notify(&incident.access_key).await;
    Ok(Redirect::to(format!("/incidents/{id}")).status(303))
}
