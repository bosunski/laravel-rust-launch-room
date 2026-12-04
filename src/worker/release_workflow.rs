use std::{sync::Arc, time::Duration};

use laravel::axum::body::{Body, to_bytes};
use laravel::queue::{Attempt, Queueable, job};
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::{Run, StepOptions, execute, workflow};
use laravel::{Result, container::Inject};
use laravel_workers::workflow::WorkersSteps;
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use worker::{
    Env, HttpRequest, Response,
    js_sys::{Function, Promise, Reflect},
    send::SendFuture,
    wasm_bindgen_futures::JsFuture,
};

use crate::{models::Receipt, workflows::incident_followup::IncidentFollowup};

use super::{
    configure,
    lab::{DISK, ensure_schema},
    worker_error,
};

#[wasm_bindgen(module = "/feature-bindings.mjs")]
extern "C" {
    #[wasm_bindgen(catch, js_name = beginRelease)]
    fn begin(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;

    #[wasm_bindgen(catch, js_name = beginIncident)]
    fn begin_incident(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;

    #[wasm_bindgen(catch, js_name = acknowledgeIncident)]
    fn acknowledge_incident(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;

    #[wasm_bindgen(catch, js_name = approveRelease)]
    fn approve(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;
}

pub async fn start(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, begin).await
}

pub async fn start_incident(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, begin_incident).await
}

pub async fn acknowledge(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, acknowledge_incident).await
}

pub async fn send_approval(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, approve).await
}

async fn invoke(env: &Env, id: &str, action: fn(&Env, &str) -> std::result::Result<Promise, JsValue>) -> Result<()> {
    SendFuture::new(async {
        JsFuture::from(action(env, id).map_err(js_error)?)
            .await
            .map_err(js_error)?;
        Ok(())
    })
    .await
}

fn js_error(error: JsValue) -> laravel::Error {
    laravel::Error::msg(worker::Error::from(error).to_string())
}

#[derive(Queueable)]
pub struct PrepareRelease {
    pub id: String,
    pub retry: bool,
    pub approval: bool,
}

#[job(name = "launch-room.prepare-release", tries = 2, backoff = 1.seconds())]
impl PrepareRelease {
    async fn handle(self, env: Inject<Env>, attempt: &Attempt) -> Result<()> {
        if self.retry && attempt.number() == 1 {
            set_queue_status(
                &self.id,
                "retrying",
                "The first attempt asked Cloudflare Queues to retry.",
            )
            .await?;
            return Err(laravel::Error::msg("Demo retry"));
        }

        let detail = format!("Laravel job finished on attempt {}.", attempt.number());
        set_queue_status(&self.id, if self.approval { "preparing" } else { "complete" }, &detail).await?;
        worker::console_log!(
            "{}",
            serde_json::json!({"event": "release.queue.completed", "run": self.id, "attempt": attempt.number()})
        );
        if self.approval {
            start(&env, &self.id).await?;
        }
        Ok(())
    }
}

#[derive(Queueable)]
struct ReleaseApproval {
    id: String,
}

#[workflow(name = "launch-room.approval")]
impl ReleaseApproval {
    async fn handle(self, run: &Run) -> Result<()> {
        let options = StepOptions {
            tries: 3,
            backoff: vec![Duration::from_secs(2)],
            timeout: None,
        };

        let step_id = self.id.clone();
        run.step_with("request approval", options.clone(), move || {
            let id = step_id.clone();
            async move { set_status(&id, "waiting", "Cloudflare Workflows is waiting for approval.").await }
        })
        .await?;

        let approved = run.wait_for::<bool>("release-approved").timeout(30.minutes()).await;
        if !matches!(approved, Ok(Some(true))) {
            let step_id = self.id.clone();
            run.step_with("expire approval", options.clone(), move || {
                let id = step_id.clone();
                async move { set_status(&id, "expired", "The approval window expired.").await }
            })
            .await?;
            return Ok(());
        }

        let step_id = self.id.clone();
        run.step_with("publish release manifest", options, move || {
            let id = step_id.clone();
            async move {
                let receipt = Receipt::query()
                    .filter(Receipt::id.eq(id.as_str()))
                    .first()
                    .await?
                    .ok_or_else(|| laravel::Error::msg("Missing release receipt"))?;
                let label = receipt.label;
                let manifest = serde_json::json!({"release": label, "run": id, "approved": true});
                laravel::storage::disk(DISK)?
                    .put(&format!("manifests/{id}.json"), manifest.to_string())
                    .await?;
                set_status(
                    &id,
                    "published",
                    "Approval received. The release manifest is stored in R2.",
                )
                .await
            }
        })
        .await?;
        Ok(())
    }
}

async fn set_queue_status(id: &str, status: &str, detail: &str) -> Result<()> {
    Receipt::query()
        .filter(
            Receipt::id.eq(id)
                & (Receipt::status.eq("queued") | Receipt::status.eq("retrying") | Receipt::status.eq("preparing")),
        )
        .update()
        .status(status)
        .detail(detail)
        .await?;
    Ok(())
}

async fn set_status(id: &str, status: &str, detail: &str) -> Result<()> {
    Receipt::query()
        .filter(Receipt::id.eq(id))
        .update()
        .status(status)
        .detail(detail)
        .await?;
    Ok(())
}

pub(super) fn step_binding(env: &Env) -> worker::Result<Option<Function>> {
    let step = Reflect::get(env, &"__runReleaseStep".into())?;
    if step.is_undefined() {
        return Ok(None);
    }
    step.dyn_into()
        .map(Some)
        .map_err(|_| worker_error("Invalid workflow step callback"))
}

#[derive(Deserialize)]
struct Input {
    id: String,
    kind: Option<String>,
    timestamp: i64,
}

pub(super) async fn run(request: HttpRequest, env: &Env, step: Function) -> worker::Result<Response> {
    ensure_schema(env).await?;
    let body = to_bytes(Body::new(request.into_body()), 1024)
        .await
        .map_err(worker_error)?;
    let input: Input = serde_json::from_slice(&body).map_err(worker_error)?;
    let wait = Reflect::get(env, &"__waitReleaseEvent".into())?
        .dyn_into::<Function>()
        .map_err(|_| worker_error("Invalid workflow wait callback"))?;
    let timestamp = Timestamp::from_millisecond(input.timestamp).map_err(worker_error)?;
    let run_id = input.id.parse().map_err(worker_error)?;
    let app = configure(env, "https://workflow.internal")?
        .try_create()
        .map_err(worker_error)?;
    app.boot().await.map_err(worker_error)?;
    app.scope(async || {
        let steps = Arc::new(WorkersSteps::new(step).with_wait(wait));
        if input.kind.as_deref() == Some("incident") {
            SendFuture::new(execute(IncidentFollowup { id: input.id }, run_id, timestamp, steps)).await
        } else {
            SendFuture::new(execute(ReleaseApproval { id: input.id }, run_id, timestamp, steps)).await
        }
    })
    .await
    .map_err(worker_error)?;
    Response::empty().map(|response| response.with_status(204))
}
