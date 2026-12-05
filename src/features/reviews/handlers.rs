use laravel::model::create;
use laravel::prelude::*;

use crate::features::books::book::Book;
use crate::features::reviews::dto::StoreReview;
use crate::features::reviews::policy::ReviewPolicy;
use crate::features::reviews::review::Review;
use crate::features::users::user::User;
use crate::http::toast;

/// The reviewer is always the signed-in user, never a field of the form.
pub async fn store(
    user: Authenticated<User>,
    book: Book,
    Valid(input): Valid<StoreReview>,
) -> laravel::Result<Redirect> {
    create!(Review {
        book_id: book.id,
        user_id: user.id,
        rating: input.rating,
        body: input.body,
    })
    .await?;

    toast("Thanks for your review.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, review: Review) -> laravel::Result<Redirect> {
    user.authorize(ReviewPolicy::delete, &review).await?;

    review.delete().await?;

    toast("Review deleted.")?;

    Ok(Redirect::back())
}
