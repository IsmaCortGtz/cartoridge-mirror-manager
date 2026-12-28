use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_events", |table| {
            table.id();
            table
                .foreign_id("actor_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action").length(96);
            table.string("target_type").length(64).nullable();
            table.string("target_id").length(128).nullable();
            table.json("metadata").default("{}");
            table.ip_address("ip_address").nullable();
            table.timestamp("created_at");

            table.index(["action", "created_at"]);
            table.index(["actor_user_id", "created_at"]);
            table.index(["target_type", "target_id"]);
        })
        .await
}
