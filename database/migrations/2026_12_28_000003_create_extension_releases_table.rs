use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("extension_releases", |table| {
            table.id();
            table.foreign_id("extension_id").constrained().cascade_on_delete();
            table.string("version").length(64);
            table.string("archive_path").length(512);
            table.string("sha256").length(64);
            table.big_integer("size");
            table.string("required_library_version").length(64);
            table.string("required_app_version").length(64);
            table.json("platforms").default("[]");
            table.json("permissions").default("[]");
            table.boolean("signed").default(false);
            table.string("signer_fingerprint").length(64).nullable();
            table.text("changelog").nullable();
            table.boolean("deprecated").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["extension_id", "version"]);
            table.index(["extension_id", "deprecated"]);
            table.index(["sha256"]);
        })
        .await
}
