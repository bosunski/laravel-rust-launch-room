use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::http::{
    handlers::{incident_evidence, incident_reports, incidents, timeline_entries},
    middleware::private_response,
};
use crate::worker::incident_timeline::IncidentTimeline;

fn routes(route: &mut Router) {
    route.get("/incidents/{id}", incidents::show);
    route.post("/incidents/{id}/timeline", timeline_entries::store);
    route.post("/incidents/{id}/evidence", incident_evidence::store);
    route.get("/incidents/{id}/evidence/{evidence}", incident_evidence::show);
    route.post("/incidents/{id}/report", incident_reports::store);
}

pub(crate) fn mount(route: &mut Router) {
    route.middleware(forward_to_timeline).group(routes);
}

pub(crate) fn serve(route: &mut Router) {
    route.middleware(private_response).group(routes);
}

#[derive(Deserialize)]
struct IncidentParams {
    id: Uuid,
}

#[middleware]
async fn forward_to_timeline(
    Params(IncidentParams { id }): Params<IncidentParams>,
    request: Request,
    _next: Next,
) -> laravel::Result<Response> {
    IncidentTimeline::forward(&id.to_string(), request).await
}
