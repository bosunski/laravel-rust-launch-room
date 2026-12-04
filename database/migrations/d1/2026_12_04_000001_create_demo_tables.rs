use laravel::{Result, db::MigrationPlan};

pub fn migrate(plan: &mut MigrationPlan<'_>) -> Result<()> {
    plan.create("sessions", |table| {
        table.string("id").primary();
        table.uuid("user_id").nullable().index();
        table.string("ip_address").length(45).nullable();
        table.text("user_agent").nullable();
        table.long_text("payload");
        table.timestamp("last_activity").index();
    })?;
    plan.create("lab_receipts", |table| {
        table.string("id").primary();
        table.string("label");
        table.string("status");
        table.text("detail");
    })?;
    plan.create("lab_users", |table| {
        table.uuid("id").primary();
        table.string("name");
        table.string("email").unique();
        table.string("password");
        table.remember_token();
    })
}
