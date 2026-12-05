use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::features::authors::author::Author;
use crate::features::reviews::review::Review;

const OLDEST_FAKE_YEAR: i32 = 1900;
const NEWEST_FAKE_YEAR: i32 = 2026;

#[model]
pub struct Book {
    pub id: u64,
    pub author_id: u64,
    pub title: String,
    pub summary: Option<String>,
    pub published_year: Option<i32>,
    /// A path under `public/` or a full URL. Seeded books have one, new books show a cloth cover.
    pub cover_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub author: BelongsTo<Author>,
    #[has_many]
    pub reviews: HasMany<Review>,
}

#[factory(Book)]
pub struct BookFactory;

impl BookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Book> {
        create!(Book {
            author: Author::factory(),
            title: fake.sentence(),
            summary: Some(fake.paragraph()),
            published_year: Some(fake.number(OLDEST_FAKE_YEAR..=NEWEST_FAKE_YEAR)),
        })
    }
}
