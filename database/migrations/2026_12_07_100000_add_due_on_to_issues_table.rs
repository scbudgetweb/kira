use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("issues", |table| {
            table.date("due_on").nullable();
        })
        .await
}
