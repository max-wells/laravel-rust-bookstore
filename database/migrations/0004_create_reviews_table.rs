use laravel::db::AnyTransaction;

pub(crate) async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reviews", |table| {
            table.id();
            table.foreign_id("book_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.small_integer("rating");
            table.text("body");
            table.timestamps();

            table.unique(["book_id", "user_id"]);
        })
        .await
}
