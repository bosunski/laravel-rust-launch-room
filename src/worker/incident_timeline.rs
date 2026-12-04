use laravel::db::migrations;
use laravel_workers::durable_database::DurableLaravel;
use wasm_bindgen::prelude::*;
use worker::{
    DurableObject, Env, Request, Response, State, durable_object, js_sys::Promise, send::SendFuture,
    wasm_bindgen_futures::JsFuture,
};

use crate::actions::incidents;

use super::{configure, worker_response};

pub const BINDING: &str = "INCIDENT_TIMELINES";

#[durable_object]
pub struct IncidentTimeline {
    laravel: DurableLaravel,
    env: Env,
}

impl DurableObject for IncidentTimeline {
    fn new(state: State, env: Env) -> Self {
        Self {
            laravel: DurableLaravel::new(
                state,
                "timeline",
                migrations!("../database/migrations/incident-timeline"),
            ),
            env,
        }
    }

    async fn fetch(&self, request: Request) -> worker::Result<Response> {
        let origin = request.url()?.origin().ascii_serialization();
        let response = self
            .laravel
            .fetch(configure(&self.env, &origin)?, request.try_into()?, self.env.clone())
            .await?;
        worker_response(response)
    }
}

#[wasm_bindgen(wasm_bindgen_futures = ::worker::wasm_bindgen_futures, js_sys = ::worker::js_sys)]
impl IncidentTimeline {
    #[wasm_bindgen(js_name = recordOpened)]
    pub async fn record_opened(&self) -> Result<(), JsValue> {
        self.laravel
            .scope(
                configure(&self.env, "https://incident-timeline.invalid")?,
                self.env.clone(),
                incidents::record_opened,
            )
            .await?;
        Ok(())
    }
}

#[wasm_bindgen]
extern "C" {
    type IncidentTimelineRpc;

    #[wasm_bindgen(method, catch, structural, js_name = recordOpened)]
    fn record_opened(this: &IncidentTimelineRpc) -> Result<Promise, JsValue>;
}

pub async fn open_timeline(env: &Env, id: &str) -> laravel::Result<()> {
    SendFuture::new(async {
        let timeline: IncidentTimelineRpc = env.durable_object(BINDING)?.get_by_name(id)?.into_rpc();
        let promise = timeline.record_opened().map_err(worker::Error::from)?;
        JsFuture::from(promise).await.map_err(worker::Error::from)?;
        Ok::<_, worker::Error>(())
    })
    .await
    .map_err(crate::worker::binding_error)
}
