use laravel::prelude::*;
use laravel::routing::resource;

use crate::features::books::handlers as books;

/// The seven CRUD routes, `/books` to `/books/{book}/edit`. Writes go through `BookPolicy`, which
/// keeps them to admins.
pub fn authenticated(route: &mut Router) {
    resource!(books);
}
