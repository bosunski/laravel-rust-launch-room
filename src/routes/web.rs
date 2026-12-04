use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use crate::http::handlers::welcome;
#[cfg(target_arch = "wasm32")]
use crate::http::handlers::{features, launch_room};

pub fn routes(route: &mut Router) {
    #[cfg(not(target_arch = "wasm32"))]
    route.get("/", welcome::show);
    #[cfg(target_arch = "wasm32")]
    {
        route.get("/", features::index);
        route.get("/launch-room", launch_room::home);
        route.get("/features/{feature}", features::show);
        route.post("/features/{feature}", features::run);
        route.get("/features/{feature}/download", features::download);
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
