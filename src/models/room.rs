use laravel::model::model;

#[model(table = "rooms")]
pub(crate) struct Room {
    pub(crate) id: String,
    pub(crate) title: String,
}
