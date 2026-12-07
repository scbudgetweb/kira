use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pages", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.foreign_id("parent_id").nullable().references("pages").cascade_on_delete();
            table.string("title");
            table.text("body").default("");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["project_id", "parent_id", "position"]);
        })
        .await
}
