use app::features::books::book::Book;
use app::features::reviews::dto::StoreReview;
use app::features::reviews::handlers;
use app::features::reviews::review::{MAX_RATING, MIN_RATING, Review};
use app::features::users::user::User;
use laravel::testing::prelude::*;

fn review(rating: i16, body: &str) -> StoreReview {
    StoreReview {
        rating,
        body: body.to_owned(),
    }
}

#[laravel::test]
async fn readers_review_a_book_as_themselves(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let book = Book::factory().create().await?;

    app.post(route!(handlers::store, &book)?)
        .acting_as(&reader)
        .form(review(MAX_RATING, "Slow start, great ending."))
        .await
        .assert_redirect();

    let saved = book.reviews().first_or_fail().await?;
    assert_eq!(saved.user_id, reader.id);
    assert_eq!(saved.rating, MAX_RATING);

    Ok(())
}

#[laravel::test]
async fn a_reader_reviews_a_book_only_once(app: Application) -> laravel::Result<()> {
    let existing = Review::factory().create().await?;
    let reader = User::find_or_fail(existing.user_id).await?;
    let book = Book::find_or_fail(existing.book_id).await?;

    app.post(route!(handlers::store, &book)?)
        .acting_as(&reader)
        .form(review(MIN_RATING, "Changed my mind."))
        .await
        .assert_forbidden();

    assert_eq!(book.reviews().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn ratings_stay_within_bounds(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let book = Book::factory().create().await?;

    for rating in [MIN_RATING - 1, MAX_RATING + 1] {
        app.post(route!(handlers::store, &book)?)
            .acting_as(&reader)
            .form(review(rating, "Off the scale."))
            .await
            .assert_invalid(&["rating"]);
    }

    Ok(())
}

#[laravel::test]
async fn readers_delete_their_own_review(app: Application) -> laravel::Result<()> {
    let review = Review::factory().create().await?;
    let reader = User::find_or_fail(review.user_id).await?;

    app.delete(route!(handlers::destroy, &review)?)
        .acting_as(&reader)
        .await
        .assert_redirect();

    app.assert_model_missing(&review).await;

    Ok(())
}

#[laravel::test]
async fn readers_cannot_delete_someone_elses_review(app: Application) -> laravel::Result<()> {
    let review = Review::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.delete(route!(handlers::destroy, &review)?)
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    app.assert_model_exists(&review).await;

    Ok(())
}

#[laravel::test]
async fn admins_moderate_any_review(app: Application) -> laravel::Result<()> {
    let review = Review::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.delete(route!(handlers::destroy, &review)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_missing(&review).await;

    Ok(())
}
