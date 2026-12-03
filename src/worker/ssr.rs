use laravel_workers::inertia::WorkersSsr;
use wasm_bindgen::prelude::*;
use worker::js_sys::Promise;

#[wasm_bindgen(module = "/.ssr/render.mjs")]
extern "C" {
    #[wasm_bindgen(catch, js_name = renderPage)]
    fn render_page(page: JsValue) -> Result<Promise, JsValue>;
}

pub(crate) fn gateway() -> WorkersSsr {
    WorkersSsr::new(render_page)
}
