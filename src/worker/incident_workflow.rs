use std::sync::Arc;

use laravel::Result;
use laravel::axum::body::{Body, to_bytes};
use laravel::time::Timestamp;
use laravel::workflow::execute;
use laravel_workers::workflow::WorkersSteps;
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use worker::{
    Env, HttpRequest, Response,
    js_sys::{Function, Promise, Reflect},
    send::SendFuture,
    wasm_bindgen_futures::JsFuture,
};

use crate::workflows::incident_followup::IncidentFollowup;

use super::{configure, lab::ensure_schema, worker_error};

#[wasm_bindgen(module = "/workflow-bindings.mjs")]
extern "C" {
    #[wasm_bindgen(catch, js_name = beginIncident)]
    fn begin_incident(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;

    #[wasm_bindgen(catch, js_name = acknowledgeIncident)]
    fn acknowledge_incident(env: &Env, id: &str) -> std::result::Result<Promise, JsValue>;
}

pub async fn start_incident(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, begin_incident).await
}

pub async fn acknowledge(env: &Env, id: &str) -> Result<()> {
    invoke(env, id, acknowledge_incident).await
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

pub(super) fn step_binding(env: &Env) -> worker::Result<Option<Function>> {
    let step = Reflect::get(env, &"__runIncidentStep".into())?;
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
    timestamp: i64,
}

pub(super) async fn run(request: HttpRequest, env: &Env, step: Function) -> worker::Result<Response> {
    ensure_schema(env).await?;
    let body = to_bytes(Body::new(request.into_body()), 1024)
        .await
        .map_err(worker_error)?;
    let input: Input = serde_json::from_slice(&body).map_err(worker_error)?;
    let wait = Reflect::get(env, &"__waitIncidentEvent".into())?
        .dyn_into::<Function>()
        .map_err(|_| worker_error("Invalid workflow wait callback"))?;
    let timestamp = Timestamp::from_millisecond(input.timestamp).map_err(worker_error)?;
    let run_id = input.id.parse().map_err(worker_error)?;
    let app = configure(env, "https://workflow.internal")?
        .try_create()
        .map_err(worker_error)?;
    app.boot().await.map_err(worker_error)?;
    app.scope(async || {
        SendFuture::new(execute(
            IncidentFollowup { id: input.id },
            run_id,
            timestamp,
            Arc::new(WorkersSteps::new(step).with_wait(wait)),
        ))
        .await
    })
    .await
    .map_err(worker_error)?;
    Response::empty().map(|response| response.with_status(204))
}
