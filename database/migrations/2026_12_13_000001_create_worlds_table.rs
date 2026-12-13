use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("worlds", |table| {
            table.id();
            table.integer("random_number");
        })
        .await
}
