use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("username").length(64).unique();
            table.string("display_name").length(128);
            table.string("role").length(32).default("maintainer");
            table.string("password");
            table.remember_token();
            table.text("two_factor").nullable();
            table.boolean("must_change_password").default(false);
            table.timestamp("disabled_at").nullable();
            table.timestamps();

            table.index(["role", "disabled_at"]);
        })
        .await
}
