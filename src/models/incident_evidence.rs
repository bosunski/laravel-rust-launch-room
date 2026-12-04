use laravel::model::model;

#[model(table = "incident_evidence", connection = "timeline")]
pub(crate) struct IncidentEvidence {
    pub id: String,
    pub name: String,
    #[serde(skip)]
    pub path: String,
    pub uploaded_at: i64,
}
