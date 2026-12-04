use laravel::model::{BelongsTo, model};

use super::Service;

#[model(connection = "lab")]
pub(crate) struct Incident {
    pub id: String,
    #[serde(skip)]
    pub workspace_id: String,
    #[serde(skip)]
    pub access_key: String,
    pub service_id: String,
    pub title: String,
    pub severity: String,
    pub state: String,
    pub opened_at: i64,
    pub reminder_at: i64,
    pub attention: String,
    pub reminded_at: Option<i64>,
    #[belongs_to]
    pub service: BelongsTo<Service>,
}
