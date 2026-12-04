use laravel::model::model;

#[model(connection = "lab")]
pub(crate) struct Service {
    pub id: String,
    pub name: String,
}
