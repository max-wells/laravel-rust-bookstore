use laravel::auth::policy;

use crate::features::authors::author::Author;
use crate::features::users::user::User;

pub struct AuthorPolicy;

/// Authors are part of the catalog, so the same rule as books: only admins curate them.
#[policy]
impl AuthorPolicy {
    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _author: &Author) -> bool {
        user.is_admin()
    }
}
