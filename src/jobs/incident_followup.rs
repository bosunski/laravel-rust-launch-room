use laravel::{
    Result,
    container::Inject,
    queue::{Queueable, job},
};
use laravel_workers::workflow::ensure_started;
use worker::Env;

use crate::{models::Incident, workflows::incident_followup::IncidentFollowup};

#[derive(Queueable)]
pub struct StartIncidentFollowup {
    pub id: String,
}

#[job(name = "incidents.start-followup", tries = 3, backoff = 2.seconds())]
impl StartIncidentFollowup {
    async fn handle(self, env: Inject<Env>) -> Result<()> {
        if Incident::query()
            .filter(
                Incident::id.eq(self.id.as_str()) & Incident::attention.eq("queued") & Incident::state.ne("resolved"),
            )
            .exists()
            .await?
        {
            ensure_started(
                &env,
                IncidentFollowup::BINDING,
                &self.id,
                serde_json::json!({ "id": &self.id }),
            )
            .await?;
        }

        Ok(())
    }
}
