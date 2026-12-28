use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("signing_keys", |table| {
            table.id();
            table.foreign_id("mirror_id").constrained().cascade_on_delete();
            table
                .foreign_id("extension_id")
                .nullable()
                .references("extensions")
                .null_on_delete();
            table.string("label").length(128);
            table.string("public_key").length(64);
            table.text("encrypted_private_key").nullable();
            table.string("fingerprint").length(64);
            table.boolean("enabled").default(true);
            table.timestamps();

            table.unique(["mirror_id", "fingerprint"]);
            table.index(["mirror_id", "enabled"]);
            table.index(["extension_id"]);
        })
        .await
}
