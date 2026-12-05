use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use crate::http::handlers::welcome;
#[cfg(target_arch = "wasm32")]
use crate::http::handlers::{
    incident_access, incident_acknowledgements, incident_reports, incident_sessions, incidents, status_updates,
};

pub fn routes(route: &mut Router) {
    #[cfg(not(target_arch = "wasm32"))]
    route.get("/", welcome::show);
    #[cfg(target_arch = "wasm32")]
    {
        use laravel::http::middleware::Throttle;

        route
            .middleware(crate::http::middleware::private_response)
            .group(|route| {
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
                route.get("/live/{id}", incidents::subscribe);
                route.get("/join/{key}", incident_access::show);
                route.post("/incidents/{id}/acknowledgements", incident_acknowledgements::store);
                route.post("/incidents/{id}/status-updates", status_updates::store);
                route.get("/incidents/{id}/report", incident_reports::show);
            });

        route.get("/status/{workspace}", status_updates::index);
    }

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
