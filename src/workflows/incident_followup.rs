use std::time::Duration;

use laravel::{
    Result,
    queue::Queueable,
    time::ToSpan,
    workflow::{Run, StepOptions, workflow},
};

use crate::{actions::incidents::notify, models::Incident};

#[derive(Queueable)]
pub(crate) struct IncidentFollowup {
    pub id: String,
}

impl IncidentFollowup {
    pub(crate) const BINDING: &str = "INCIDENT_FOLLOWUP";
    pub(crate) const ACKNOWLEDGED_EVENT: &str = "incident-acknowledged";
}

#[workflow(name = "incidents.acknowledgement")]
impl IncidentFollowup {
    async fn handle(self, run: &Run) -> Result<()> {
        let options = StepOptions {
            tries: 3,
            backoff: vec![Duration::from_secs(2)],
            timeout: None,
        };
        let id = self.id.clone();
        let watching = run
            .step_with("Start acknowledgement timer", options.clone(), move || {
                let id = id.clone();
                async move { change_attention(&id, "queued", "watching").await }
            })
            .await?;
        if !watching {
            return Ok(());
        }

        let signal = run
            .wait_for::<bool>(Self::ACKNOWLEDGED_EVENT)
            .timeout(1.minutes())
            .await;
        if !matches!(signal, Ok(Some(true))) {
            run.step_with("Escalate unacknowledged incident", options, move || {
                let id = self.id.clone();
                async move { change_attention(&id, "watching", "escalated").await }
            })
            .await?;
        }

        Ok(())
    }
}

async fn change_attention(id: &str, from: &str, to: &str) -> Result<bool> {
    let query = Incident::query().filter(Incident::id.eq(id) & Incident::state.ne("resolved"));
    let changed = query
        .clone()
        .filter(Incident::attention.eq(from))
        .update()
        .attention(to)
        .await?;
    if let Some(incident) = query.filter(Incident::attention.eq(to)).first().await? {
        if changed != 0 {
            notify(&incident.access_key).await;
        }
        return Ok(true);
    }

    Ok(false)
}
