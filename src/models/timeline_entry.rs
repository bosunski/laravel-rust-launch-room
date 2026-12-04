use laravel::model::model;

#[model(connection = "timeline")]
pub(crate) struct TimelineEntry {
    pub id: String,
    pub text: String,
    pub recorded_at: i64,
}
