use app::features::auth::handlers as auth;
use app::features::authors::author::Author;
use app::features::authors::handlers as author_handlers;
use app::features::books::book::Book;
use app::features::books::dto::BookForm;
use app::features::books::handlers;
use app::features::reviews::review::{MAX_RATING, MIN_RATING, Review};
use app::features::users::user::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const PUBLISHED_YEAR: i32 = 2014;

fn form(author: &Author, title: &str) -> BookForm {
    BookForm {
        author_id: author.id,
        title: title.to_owned(),
        summary: None,
        published_year: Some(PUBLISHED_YEAR),
    }
}

#[laravel::test]
async fn signed_in_users_browse_the_catalog(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = Book::factory().create().await?;

    app.get(route!(handlers::index)?).acting_as(&user).await.assert_ok();
    app.get(route!(handlers::show, &book)?)
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_before_browsing(app: Application) -> laravel::Result<()> {
    let book = Book::factory().create().await?;
    let author = Author::find_or_fail(book.author_id).await?;

    for url in [
        route!(handlers::index)?,
        route!(handlers::show, &book)?,
        route!(author_handlers::show, &author)?,
    ] {
        app.get(url).await.assert_redirect_to(route!(auth::show_login)?);
    }

    Ok(())
}

#[laravel::test]
async fn the_catalog_filters_by_author_slug(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let le_guin = create!(Author::factory() { name: "Ursula K. Le Guin" }).await?;
    let earthsea = create!(Book::factory() { author_id: le_guin.id }).await?;
    Book::factory().create().await?;

    assert_eq!(le_guin.slug, "ursula-k-le-guin");

    app.get(format!("{}?author={}", route!(handlers::index)?, le_guin.slug))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("books/index")
        .has_count("books.data", 1)
        .equals("books.data.0.id", earthsea.id)
        .equals("filters.author", "ursula-k-le-guin");

    Ok(())
}

#[laravel::test]
async fn the_catalog_searches_titles_whatever_the_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let foundation = create!(Book::factory() { title: "Foundation" }).await?;
    create!(Book::factory() { title: "Dune" }).await?;

    app.get(format!("{}?q=FOUND", route!(handlers::index)?))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("books.data", 1)
        .equals("books.data.0.id", foundation.id)
        .equals("filters.q", "FOUND");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_before_adding_a_book(app: Application) -> laravel::Result<()> {
    app.get(route!(handlers::create)?)
        .await
        .assert_redirect_to(route!(auth::show_login)?);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_add_books(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let author = Author::factory().create().await?;

    app.get(route!(handlers::create)?)
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.post(route!(handlers::store)?)
        .acting_as(&user)
        .form(form(&author, "Not mine to add"))
        .await
        .assert_forbidden();

    assert!(!author.books().exists().await?);

    Ok(())
}

#[laravel::test]
async fn admins_add_a_book(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = Author::factory().create().await?;

    app.get(route!(handlers::create)?).acting_as(&admin).await.assert_ok();

    app.post(route!(handlers::store)?)
        .acting_as(&admin)
        .form(form(&author, "Lagoon"))
        .await
        .assert_redirect();

    let book = author.books().first_or_fail().await?;
    assert_eq!(book.title, "Lagoon");
    assert_eq!(book.published_year, Some(PUBLISHED_YEAR));

    Ok(())
}

#[laravel::test]
async fn admins_update_a_book(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let book = Book::factory().create().await?;
    let author = Author::find_or_fail(book.author_id).await?;

    app.put(route!(handlers::update, &book)?)
        .acting_as(&admin)
        .form(form(&author, "A better title"))
        .await
        .assert_redirect_to(route!(handlers::show, &book)?);

    assert_eq!(Book::find_or_fail(book.id).await?.title, "A better title");

    Ok(())
}

#[laravel::test]
async fn a_book_needs_an_existing_author(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ghost = Author::factory().create().await?;
    let orphan = form(&ghost, "Orphan");
    ghost.delete().await?;

    app.post(route!(handlers::store)?)
        .acting_as(&admin)
        .form(orphan)
        .await
        .assert_invalid(&["author_id"]);

    Ok(())
}

#[laravel::test]
async fn admins_delete_a_book_with_its_reviews(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let review = Review::factory().create().await?;
    let book = Book::find_or_fail(review.book_id).await?;

    app.delete(route!(handlers::destroy, &book)?)
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(handlers::index)?);

    app.assert_model_missing(&book).await;
    app.assert_model_missing(&review).await;

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_delete_books(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = Book::factory().create().await?;

    app.delete(route!(handlers::destroy, &book)?)
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_model_exists(&book).await;

    Ok(())
}

#[laravel::test]
async fn the_book_page_carries_its_rating(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let book = Book::factory().create().await?;
    for rating in [MIN_RATING, MAX_RATING] {
        create!(Review::factory() { book_id: book.id, rating }).await?;
    }

    app.get(route!(handlers::show, &book)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("books/show")
        .equals("book.reviews_count", 2)
        .equals("book.reviews_avg_rating", f64::from(MIN_RATING + MAX_RATING) / 2.0);

    Ok(())
}
