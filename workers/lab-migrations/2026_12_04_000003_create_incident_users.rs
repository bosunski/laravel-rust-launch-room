use laravel::{Result, db::MigrationPlan};

pub fn migrate(plan: &mut MigrationPlan<'_>) -> Result<()> {
    plan.create("incident_users", |table| {
        table.uuid("id").primary();
        table.string("workspace_id").unique();
        table.string("name");
        table.string("email").unique();
        table.string("password");
        table.remember_token();
    })
}
