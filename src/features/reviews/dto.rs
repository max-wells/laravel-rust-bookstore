use serde::Serialize;

use crate::features::reviews::policy::ReviewPolicy;

/// No `user_id` and no `book_id`: the reviewer is the signed-in user, the book comes from the URL.
#[laravel::input]
#[derive(Serialize)]
#[validate(authorize(ReviewPolicy::create, route("book")))]
pub struct StoreReview {
    /// `MIN_RATING..=MAX_RATING`. Rules take literals only; `tests/reviews.rs` keeps them in step.
    #[validate(required, min_value(1), max_value(5))]
    pub rating: i16,
    #[validate(required, max_length(2000))]
    pub body: String,
}
