use laravel::{Result, db::MigrationPlan};

#[laravel::db::migration(connection = "timeline")]
pub fn migrate(plan: &mut MigrationPlan<'_>) -> Result<()> {
    plan.create("timeline_entries", |table| {
        table.string("id").primary();
        table.text("text");
        table.big_integer("recorded_at").index();
    })?;
    plan.create("incident_evidence", |table| {
        table.string("id").primary();
        table.string("name");
        table.text("path");
        table.big_integer("uploaded_at").index();
    })
}
