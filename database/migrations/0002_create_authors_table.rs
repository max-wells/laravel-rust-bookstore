use laravel::db::AnyTransaction;

pub(crate) async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authors", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("bio").nullable();
            table.timestamps();
        })
        .await
}
