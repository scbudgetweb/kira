use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issues", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.foreign_id("status_id").constrained().no_action_on_delete();
            table.foreign_id("parent_id").nullable().references("issues").null_on_delete();
            table.integer("number");
            table.string("issue_type").default("task");
            table.string("title");
            table.text("description").nullable();
            table.string("priority").default("medium");
            table.integer("position").default(0);
            table.timestamps();

            table.unique(["project_id", "number"]);
            table.index(["status_id", "position"]);
        })
        .await
}
