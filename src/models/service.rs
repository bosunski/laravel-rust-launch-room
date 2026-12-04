use laravel::model::model;

#[model]
pub(crate) struct Service {
    pub id: String,
    pub name: String,
}
