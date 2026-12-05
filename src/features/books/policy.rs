use laravel::auth::policy;

use crate::features::books::book::Book;
use crate::features::users::user::User;

pub struct BookPolicy;

/// Only admins curate the catalog. Reading and reviewing is open to every signed-in user.
#[policy]
impl BookPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _book: &Book) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _book: &Book) -> bool {
        user.is_admin()
    }
}
