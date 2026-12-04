use laravel::{Result, db::MigrationPlan};

pub fn migrate(plan: &mut MigrationPlan<'_>) -> Result<()> {
    plan.create("rooms", |table| {
        table.string("id").primary();
        table.string("title");
    })?;
    plan.create("checks", |table| {
        table.string("id").primary();
        table.string("title");
        table.string("stage");
        table.integer("complete").default(0);
        table.integer("position");
    })
}
