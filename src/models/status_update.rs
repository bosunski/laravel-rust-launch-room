use laravel::model::model;

#[model(connection = "lab")]
pub(crate) struct StatusUpdate {
    #[serde(skip)]
    pub id: String,
    #[serde(skip)]
    pub workspace_id: String,
    #[serde(skip)]
    pub incident_id: String,
    pub service_name: String,
    pub message: String,
    pub state: String,
    pub published_at: i64,
}
