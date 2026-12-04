use laravel::Result;
use serde::Deserialize;
use worker::Env;

use crate::workflows::incident_followup::IncidentFollowup;

const BINDING: &str = "INCIDENT_FOLLOWUP";
const ACKNOWLEDGED: &str = "incident-acknowledged";

#[derive(Deserialize)]
pub(super) struct Input {
    id: String,
}

pub(super) fn followup(input: Input) -> IncidentFollowup {
    IncidentFollowup { id: input.id }
}

pub async fn start_incident(env: &Env, id: &str) -> Result<()> {
    laravel_workers::workflow::ensure_started(env, BINDING, id, serde_json::json!({ "id": id })).await
}

pub async fn acknowledge(env: &Env, id: &str) -> Result<()> {
    laravel_workers::workflow::signal(env, BINDING, id, ACKNOWLEDGED, true).await
}
