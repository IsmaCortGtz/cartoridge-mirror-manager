use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("mirrors", |table| {
            table.text("manifest_schema").nullable();
        })
        .await
}