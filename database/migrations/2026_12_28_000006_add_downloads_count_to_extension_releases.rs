use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("extension_releases", |table| {
            table.big_integer("downloads_count").default(0);
        })
        .await
}
