use laravel::prelude::*;
use laravel::routing::resource;

use crate::features::authors::handlers as authors;

/// `/authors/{author}` by slug. Adding and editing go through `AuthorPolicy`, which keeps them to
/// admins. No `index` (the catalog filter lists authors) and no `destroy` (books restrict it).
pub fn authenticated(route: &mut Router) {
    resource!(authors::{show, create, store, edit, update});
}
