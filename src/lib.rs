mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod config;
#[cfg(not(target_arch = "wasm32"))]
mod console;
#[cfg(not(target_arch = "wasm32"))]
pub mod events;
pub mod http;
#[cfg(not(target_arch = "wasm32"))]
pub mod listeners;
pub mod models;
pub mod routes;
#[cfg(not(target_arch = "wasm32"))]
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;

#[cfg(target_arch = "wasm32")]
mod worker;

pub use app::{configure, create};

#[cfg(target_arch = "wasm32")]
mod actions;

#[cfg(target_arch = "wasm32")]
mod jobs;

#[cfg(target_arch = "wasm32")]
mod workflows;
