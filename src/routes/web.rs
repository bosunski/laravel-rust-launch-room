use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use crate::http::handlers::welcome;
#[cfg(target_arch = "wasm32")]
use crate::http::handlers::{
    incident_access, incident_acknowledgements, incident_evidence, incident_reports, incident_sessions, incidents,
    launch_room, status_updates, timeline_entries,
};

pub fn routes(route: &mut Router) {
    #[cfg(not(target_arch = "wasm32"))]
    route.get("/", welcome::show);
    #[cfg(target_arch = "wasm32")]
    {
        use laravel::http::middleware::Throttle;

        route.get("/", incidents::index);
        route.get("/login", incident_sessions::new);
        route.get("/register", incident_sessions::registration);
        route
            .post("/login", incident_sessions::store)
            .middleware(Throttle::per_minute(12));
        route
            .post("/register", incident_sessions::register)
            .middleware(Throttle::per_minute(8));
        route.post("/logout", incident_sessions::destroy);
        route.get("/incidents/create", incidents::create);
        route.post("/incidents", incidents::store);
        route.get("/incidents/{id}", incidents::show);
        route.get("/join/{key}", incident_access::show);
        route.post("/incidents/{id}/timeline", timeline_entries::store);
        route.post("/incidents/{id}/acknowledgements", incident_acknowledgements::store);
        route.post("/incidents/{id}/evidence", incident_evidence::store);
        route.get("/incidents/{id}/evidence/{evidence}", incident_evidence::show);
        route.post("/incidents/{id}/status-updates", status_updates::store);
        route.post("/incidents/{id}/report", incident_reports::store);
        route.get("/incidents/{id}/report", incident_reports::show);
        route.get("/status/{workspace}", status_updates::index);
        route.get("/launch-room", launch_room::home);
        route.post("/rooms", launch_room::create);
        route.get("/rooms/{id}", launch_room::show);
        route.post("/rooms/{id}/checks", launch_room::add);
        route.post("/rooms/{id}/checks/{check}/{status}", launch_room::update);
        route.post("/rooms/{id}/evidence", launch_room::attach);
        route.get("/rooms/{id}/files/{kind}", launch_room::download);
        route.post("/rooms/{id}/release", launch_room::request_approval);
        route.post("/rooms/{id}/approve", launch_room::approve_release);
    }

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
