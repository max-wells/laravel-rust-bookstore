use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::features::books::book::Book;
use crate::features::users::user::User;

pub const MIN_RATING: i16 = 1;
pub const MAX_RATING: i16 = 5;

#[model]
pub struct Review {
    pub id: u64,
    pub book_id: u64,
    pub user_id: u64,
    pub rating: i16,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub book: BelongsTo<Book>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Review)]
pub struct ReviewFactory;

impl ReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Review> {
        create!(Review {
            book: Book::factory(),
            user: User::factory(),
            rating: fake.number(MIN_RATING..=MAX_RATING),
            body: fake.paragraph(),
        })
    }
}
