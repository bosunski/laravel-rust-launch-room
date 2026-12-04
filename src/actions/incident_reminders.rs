use laravel::{Result, container::Inject};
use laravel_workers::schedule::ScheduledAt;

use crate::{actions::incidents::notify, jobs::incident_followup::StartIncidentFollowup, models::Incident};

pub async fn send(at: Inject<ScheduledAt>) -> Result<()> {
    let now = at.0.as_millisecond();
    let overdue = Incident::query()
        .filter(Incident::state.ne("resolved") & Incident::reminder_at.le(now) & Incident::reminded_at.is_null())
        .order_by(Incident::reminder_at.asc())
        .limit(40)
        .get()
        .await?;

    for incident in overdue {
        if incident.attention == "queued" {
            StartIncidentFollowup {
                id: incident.id.clone(),
            }
            .dispatch()
            .await?;
        }
        let changed = Incident::query()
            .filter(Incident::id.eq(incident.id) & Incident::state.ne("resolved") & Incident::reminded_at.is_null())
            .update()
            .reminded_at(Some(now))
            .await?;
        if changed != 0 {
            notify(&incident.access_key).await;
        }
    }

    Ok(())
}
