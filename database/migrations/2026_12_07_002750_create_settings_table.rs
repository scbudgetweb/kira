use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("app_name").default("Kira");
            table.string("theme").default("light");
            table.string("logo_path").nullable();
            table.timestamps();
        })
        .await
}
