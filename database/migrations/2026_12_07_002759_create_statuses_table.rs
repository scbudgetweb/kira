use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("statuses", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name");
            table.integer("position").default(0);
            table.boolean("is_done").default(false);
            table.timestamps();

            table.index(["project_id", "position"]);
        })
        .await
}
