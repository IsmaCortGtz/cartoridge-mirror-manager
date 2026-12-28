use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("extensions", |table| {
            table.id();
            table.foreign_id("mirror_id").constrained().cascade_on_delete();
            table.string("extension_id").length(128);
            table.string("name").length(128);
            table.string("author").length(128);
            table.text("description").nullable();
            table.string("license").length(64).nullable();
            table.json("keywords").default("[]");
            table.string("cover_path").length(512).nullable();
            table.string("icon_path").length(512).nullable();
            table.json("metadata").default("{}");
            table.boolean("published").default(true);
            table.timestamps();

            table.unique(["mirror_id", "extension_id"]);
            table.index(["mirror_id", "published"]);
        })
        .await
}
