use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("name");
            table.string("key").length(10).unique();
            table.text("description").nullable();
            table.integer("next_number").default(1);
            table.timestamps();
        })
        .await
}
