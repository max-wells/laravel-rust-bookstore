use laravel::db::AnyTransaction;

pub(crate) async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.foreign_id("author_id").constrained().restrict_on_delete();
            table.string("title");
            table.text("summary").nullable();
            table.integer("published_year").nullable();
            table.string("cover_url").nullable();
            table.timestamps();

            table.index(["author_id", "created_at"]);
        })
        .await
}
