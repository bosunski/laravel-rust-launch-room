use laravel::db::seeder;
use laravel::model::create;

use crate::models::IncidentUser;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(IncidentUser {
        id: laravel::str::uuid(),
        workspace_id: laravel::str::uuid().to_string(),
        name: "Test User",
        email: "test@example.com",
        password: "password",
    })
    .await?;

    Ok(())
}
