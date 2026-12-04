use laravel::model::model;

#[model(table = "checks")]
pub(crate) struct Check {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) stage: String,
    pub(crate) complete: i64,
    pub(crate) position: i64,
}
