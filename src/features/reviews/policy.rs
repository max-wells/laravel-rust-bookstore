use laravel::auth::{Access, policy};

use crate::features::books::book::Book;
use crate::features::reviews::review::Review;
use crate::features::users::user::User;

pub struct ReviewPolicy;

#[policy]
impl ReviewPolicy {
    pub async fn create(user: &User, book: &Book) -> laravel::Result<Access> {
        let already_reviewed = book.reviews().filter(Review::user_id.eq(user.id)).exists().await?;

        if already_reviewed {
            return Ok(Access::deny("You already reviewed this book."));
        }

        Ok(Access::allow())
    }

    /// Readers delete their own reviews; admins moderate everyone's.
    pub fn delete(user: &User, review: &Review) -> bool {
        review.user_id == user.id || user.is_admin()
    }
}
