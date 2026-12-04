#[cfg(not(target_arch = "wasm32"))]
mod user;

#[cfg(not(target_arch = "wasm32"))]
pub use user::{User, UserFactory};

#[cfg(target_arch = "wasm32")]
mod receipt;
#[cfg(target_arch = "wasm32")]
pub(crate) use receipt::Receipt;

#[cfg(target_arch = "wasm32")]
mod incident_user;
#[cfg(target_arch = "wasm32")]
pub(crate) use incident_user::IncidentUser;

#[cfg(target_arch = "wasm32")]
mod room;
#[cfg(target_arch = "wasm32")]
pub(crate) use room::Room;

#[cfg(target_arch = "wasm32")]
mod check;
#[cfg(target_arch = "wasm32")]
pub(crate) use check::Check;

#[cfg(target_arch = "wasm32")]
mod incident;
#[cfg(target_arch = "wasm32")]
pub(crate) use incident::Incident;

#[cfg(target_arch = "wasm32")]
mod service;
#[cfg(target_arch = "wasm32")]
pub(crate) use service::Service;

#[cfg(target_arch = "wasm32")]
mod status_update;
#[cfg(target_arch = "wasm32")]
pub(crate) use status_update::StatusUpdate;

#[cfg(target_arch = "wasm32")]
mod timeline_entry;
#[cfg(target_arch = "wasm32")]
pub(crate) use timeline_entry::TimelineEntry;

#[cfg(target_arch = "wasm32")]
mod incident_evidence;
#[cfg(target_arch = "wasm32")]
pub(crate) use incident_evidence::IncidentEvidence;
