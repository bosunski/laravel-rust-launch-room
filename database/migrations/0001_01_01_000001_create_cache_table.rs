use laravel::db::AnyTransaction;

mod framework {
    laravel::cache::tables!();
}

#[laravel::db::migration(connection = "postgres")]
pub async fn migrate(transaction: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    framework::migrate(transaction).await
}
