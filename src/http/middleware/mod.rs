mod handle_inertia_requests;
#[cfg(target_arch = "wasm32")]
mod response_privacy;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
#[cfg(target_arch = "wasm32")]
pub(crate) use response_privacy::private_response;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
