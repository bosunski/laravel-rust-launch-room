use laravel::{
    Result,
    container::Inject,
    queue::{Queueable, job},
};
use worker::Env;

use crate::{models::Incident, worker::incident_workflow::start_incident};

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
            start_incident(&env, &self.id).await?;
        }

        Ok(())
    }
}
