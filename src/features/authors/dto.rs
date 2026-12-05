use serde::Serialize;

use crate::features::authors::author::Author;
use crate::features::authors::policy::AuthorPolicy;

/// The slug is derived from the name (see `Author`'s hooks), so neither form carries one.
#[laravel::input(fills = Author)]
#[derive(Serialize)]
#[validate(authorize(AuthorPolicy::create))]
pub struct StoreAuthor {
    #[validate(required, max_length(255), unique(Author::name))]
    pub name: String,
    #[validate(max_length(5000))]
    pub bio: Option<String>,
}

/// Same fields as `StoreAuthor`, but its own ability and the author's current name stays allowed.
#[laravel::input(fills = Author)]
#[derive(Serialize)]
#[validate(authorize(AuthorPolicy::update, route("author")))]
pub struct UpdateAuthor {
    #[validate(required, max_length(255), unique(Author::name, ignore = route("author")))]
    pub name: String,
    #[validate(max_length(5000))]
    pub bio: Option<String>,
}
