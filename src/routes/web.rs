use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::http::handlers::launch_room;
#[cfg(not(target_arch = "wasm32"))]
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    #[cfg(not(target_arch = "wasm32"))]
    route.get("/", welcome::show);
    #[cfg(target_arch = "wasm32")]
    {
        route.get("/", launch_room::home);
        route.post("/rooms", launch_room::create);
        route.get("/rooms/{id}", launch_room::show);
        route.post("/rooms/{id}/checks", launch_room::add);
        route.post("/rooms/{id}/checks/{check}/{status}", launch_room::update);
    }

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
