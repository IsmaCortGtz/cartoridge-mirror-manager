use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mirrors", |table| {
            table.id();
            table.string("slug").length(64).unique();
            table.string("name").length(128);
            table.text("description").nullable();
            table.string("public_url").length(512).nullable();
            table.boolean("is_default").default(false);
            table.string("access_mode").length(32).default("public");
            table.string("read_token_hash").length(64).nullable();
            table.string("read_token_header").length(64).default("Authorization");
            table.boolean("allow_unsigned_uploads").default(true);
            table.boolean("default_sign_uploads").default(false);
            table.big_integer("max_archive_bytes").default(268_435_456);
            table.boolean("enabled").default(true);
            table.timestamps();

            table.index(["is_default", "enabled"]);
        })
        .await
}
