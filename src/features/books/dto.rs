use laravel::time::Timestamp;
use serde::Serialize;

use crate::features::authors::author::Author;
use crate::features::books::book::Book;

/// `?author=isaac-asimov&q=foundation` on the catalog. Serialized back into the pagination links.
#[laravel::query]
#[derive(Serialize)]
pub struct CatalogFilters {
    #[validate(max_length(100))]
    pub author: Option<String>,
    #[validate(max_length(100))]
    pub q: Option<String>,
}

/// Create and edit share one form, so `store` and `update` each authorize with their own `BookPolicy` ability.
#[laravel::input(fills = Book)]
#[derive(Serialize)]
#[validate(authenticated)]
pub struct BookForm {
    #[validate(required, exists(Author::id))]
    pub author_id: u64,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(5000))]
    pub summary: Option<String>,
    #[validate(min_value(0), max_value(2100))]
    pub published_year: Option<i32>,
}

/// What the book page shows of a review: the reviewer's name, never their email.
#[derive(Serialize)]
pub struct ReviewItem {
    pub id: u64,
    pub rating: i16,
    pub body: String,
    pub reviewer: String,
    pub created_at: Timestamp,
    pub can_delete: bool,
}
