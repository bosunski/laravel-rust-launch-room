use laravel::axum::http::{
    HeaderValue,
    header::{CACHE_CONTROL, REFERRER_POLICY},
};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn private_response(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    response
}
