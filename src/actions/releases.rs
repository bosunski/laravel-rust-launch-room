use laravel::{Result, prelude::*};
use worker::Env;

use crate::{models::Receipt, worker::release_workflow};

pub(crate) async fn find(id: &str) -> Result<Option<Receipt>> {
    Receipt::query().filter(Receipt::id.eq(id)).first().await
}

pub(crate) async fn approve(request: &Request, id: &str) -> Result<()> {
    let receipt = find(id).await?.ok_or_else(|| laravel::abort(404))?;
    if receipt.status != "waiting" {
        return Err(laravel::abort_with(
            409,
            "Wait until the workflow is awaiting approval.",
        ));
    }
    release_workflow::send_approval(env(request)?, id).await
}

pub(crate) fn env(request: &Request) -> Result<&Env> {
    request
        .extension::<Env>()
        .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))
}

pub(crate) async fn broadcast(channel: &str, value: &str) -> Result<()> {
    laravel::broadcast::private(format!("launch.{channel}"))
        .send_now("launch.updated", serde_json::json!({ "message": value }))
        .via("launch")
        .await
}
