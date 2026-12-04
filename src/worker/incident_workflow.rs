use laravel::Result;
use laravel::routing::Router;
use worker::Env;

use crate::workflows::incident_followup::IncidentFollowup;

const BINDING: &str = "INCIDENT_FOLLOWUP";
const ACKNOWLEDGED: &str = "incident-acknowledged";

pub(super) fn routes(route: &mut Router) {
    laravel_workers::workflow::register::<IncidentFollowup>(route);
}

pub async fn start_incident(env: &Env, id: &str) -> Result<()> {
    laravel_workers::workflow::ensure_started(env, BINDING, id, serde_json::json!({ "id": id })).await
}

pub async fn acknowledge(env: &Env, id: &str) -> Result<()> {
    laravel_workers::workflow::signal(env, BINDING, id, ACKNOWLEDGED, true).await
}
