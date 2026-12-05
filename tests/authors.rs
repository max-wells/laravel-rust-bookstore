use app::features::authors::author::Author;
use app::features::authors::dto::{StoreAuthor, UpdateAuthor};
use app::features::authors::handlers;
use app::features::books::book::Book;
use app::features::users::user::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const BOOKS_BY_AUTHOR: usize = 2;

fn store_form(name: &str) -> StoreAuthor {
    StoreAuthor {
        name: name.to_owned(),
        bio: None,
    }
}

fn update_form(name: &str) -> UpdateAuthor {
    UpdateAuthor {
        name: name.to_owned(),
        bio: None,
    }
}

#[laravel::test]
async fn admins_add_an_author(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get(route!(handlers::create)?).acting_as(&admin).await.assert_ok();

    app.post(route!(handlers::store)?)
        .acting_as(&admin)
        .form(store_form("Octavia E. Butler"))
        .await
        .assert_redirect();

    let author = Author::query()
        .filter(Author::name.eq("Octavia E. Butler"))
        .first_or_fail()
        .await?;
    assert_eq!(author.slug, "octavia-e-butler");

    Ok(())
}

#[laravel::test]
async fn renaming_an_author_moves_their_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = create!(Author::factory() { name: "Iain Banks" }).await?;

    app.get(route!(handlers::edit, &author)?)
        .acting_as(&admin)
        .await
        .assert_ok();

    let renamed = app
        .put(route!(handlers::update, &author)?)
        .acting_as(&admin)
        .form(update_form("Iain M. Banks"))
        .await;

    let author = Author::find_or_fail(author.id).await?;
    assert_eq!(author.slug, "iain-m-banks");
    renamed.assert_redirect_to(route!(handlers::show, &author)?);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_manage_authors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let author = Author::factory().create().await?;

    app.get(route!(handlers::create)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post(route!(handlers::store)?)
        .acting_as(&user)
        .form(store_form("Not mine to add"))
        .await
        .assert_forbidden();
    app.get(route!(handlers::edit, &author)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.put(route!(handlers::update, &author)?)
        .acting_as(&user)
        .form(update_form("Not mine to rename"))
        .await
        .assert_forbidden();

    assert_eq!(Author::find_or_fail(author.id).await?.name, author.name);

    Ok(())
}

#[laravel::test]
async fn author_names_are_unique(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = Author::factory().create().await?;

    app.post(route!(handlers::store)?)
        .acting_as(&admin)
        .form(store_form(&author.name))
        .await
        .assert_invalid(&["name"]);

    app.put(route!(handlers::update, &author)?)
        .acting_as(&admin)
        .form(update_form(&author.name))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_author_page_lists_their_books(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let author = Author::factory()
        .has(Author::books, Book::factory().count(BOOKS_BY_AUTHOR))
        .create()
        .await?;

    app.get(route!(handlers::show, &author)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("authors/show")
        .has_count("books", BOOKS_BY_AUTHOR)
        .equals("can_edit", false);

    Ok(())
}
