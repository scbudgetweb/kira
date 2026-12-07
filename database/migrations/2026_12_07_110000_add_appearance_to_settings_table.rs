use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table.string("appearance").default("light");
            table.string("dark_theme").default("dark");
        })
        .await
}
