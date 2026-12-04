use laravel::{
    auth::{Authenticatable, RememberToken},
    hash::PasswordHash,
    model::model,
};

#[model(table = "incident_users", connection = "lab")]
#[derive(Authenticatable)]
pub(crate) struct IncidentUser {
    pub id: uuid::Uuid,
    #[serde(skip)]
    pub workspace_id: String,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}
