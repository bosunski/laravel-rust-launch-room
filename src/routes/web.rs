#[cfg(any(target_arch = "wasm32", test))]
use laravel::axum::http::Method;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use crate::http::handlers::welcome;
#[cfg(target_arch = "wasm32")]
use crate::http::handlers::{
    incident_access, incident_acknowledgements, incident_evidence, incident_reports, incident_sessions, incidents,
    status_updates, timeline_entries,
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
                route.get("/incidents/{id}", incidents::show);
                route.get("/join/{key}", incident_access::show);
                route.post("/incidents/{id}/timeline", timeline_entries::store);
                route.post("/incidents/{id}/acknowledgements", incident_acknowledgements::store);
                route.post("/incidents/{id}/evidence", incident_evidence::store);
                route.get("/incidents/{id}/evidence/{evidence}", incident_evidence::show);
                route.post("/incidents/{id}/status-updates", status_updates::store);
                route.post("/incidents/{id}/report", incident_reports::store);
                route.get("/incidents/{id}/report", incident_reports::show);
            });

        route.get("/status/{workspace}", status_updates::index);
    }

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

/// Routes that need an incident's SQLite connection before Laravel handles the request.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn timeline_target(method: &Method, path: &str) -> Option<uuid::Uuid> {
    let mut segments = path.strip_prefix("/incidents/")?.split('/');
    let id = segments.next()?;
    match (method, segments.next(), segments.next(), segments.next()) {
        (&Method::GET | &Method::HEAD, None, None, None)
        | (&Method::POST, Some("timeline" | "evidence" | "report"), None, None) => {}
        (&Method::GET | &Method::HEAD, Some("evidence"), Some(file), None) if !file.is_empty() => {}
        _ => return None,
    }
    id.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{Method, timeline_target};

    #[test]
    fn only_sqlite_routes_target_the_incident_object() {
        let id = uuid::Uuid::nil();
        let base = format!("/incidents/{id}");
        let forwarded = [
            (Method::GET, ""),
            (Method::HEAD, ""),
            (Method::POST, "/timeline"),
            (Method::POST, "/evidence"),
            (Method::GET, "/evidence/file"),
            (Method::HEAD, "/evidence/file"),
            (Method::POST, "/report"),
        ];
        for (method, suffix) in forwarded {
            assert_eq!(
                timeline_target(&method, &format!("{base}{suffix}")),
                Some(id),
                "{method} {suffix}"
            );
        }

        let main_worker = [
            (Method::POST, "/acknowledgements"),
            (Method::POST, "/status-updates"),
            (Method::GET, "/report"),
            (Method::POST, ""),
            (Method::POST, "/report/extra"),
            (Method::GET, "/evidence/"),
            (Method::GET, "/evidence/file/extra"),
        ];
        for (method, suffix) in main_worker {
            assert_eq!(
                timeline_target(&method, &format!("{base}{suffix}")),
                None,
                "{method} {suffix}"
            );
        }

        assert_eq!(timeline_target(&Method::GET, "/incidents/create"), None);
        assert_eq!(timeline_target(&Method::POST, "/incidents/not-a-uuid/timeline"), None);
    }
}
