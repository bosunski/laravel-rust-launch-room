use laravel::{Result, db::MigrationPlan};

pub fn migrate(plan: &mut MigrationPlan<'_>) -> Result<()> {
    plan.create("services", |table| {
        table.string("id").primary();
        table.string("name");
    })?;
    plan.create("incidents", |table| {
        table.string("id").primary();
        table.string("workspace_id");
        table.string("access_key").unique();
        table.string("service_id");
        table.string("title");
        table.string("severity");
        table.string("state");
        table.big_integer("opened_at");
        table.big_integer("reminder_at");
        table.string("attention");
        table.big_integer("reminded_at").nullable();
        table.index(["workspace_id", "state", "opened_at"]);
        table.index(["state", "reminder_at"]);
    })?;
    plan.create("status_updates", |table| {
        table.string("id").primary();
        table.string("workspace_id");
        table.string("incident_id").index();
        table.string("service_name");
        table.text("message");
        table.string("state");
        table.big_integer("published_at");
        table.index(["workspace_id", "published_at"]);
    })
}
