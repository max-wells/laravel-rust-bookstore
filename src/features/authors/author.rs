use laravel::db::Builder;
use laravel::model::{Changes, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::features::books::book::Book;

/// Bound by slug in URLs: `/authors/isaac-asimov`, `/?author=isaac-asimov`.
#[model(hooks, route_key = "slug")]
pub struct Author {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub bio: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub books: HasMany<Book>,
}

impl Author {
    /// Authors as the catalog filter and the book form list them.
    pub fn alphabetical(query: Builder<Self>) -> Builder<Self> {
        query.order_by(Self::name)
    }
}

/// The slug always follows the name, so no caller ever sets it.
impl Hooks for Author {
    async fn creating(author: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(slug) = author.get(Self::name).map(|name| name.ascii().slug()) {
            author.set(Self::slug, slug);
        }

        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Self::name) {
            self.slug = self.name.ascii().slug();
        }

        Ok(())
    }
}

#[factory(Author)]
pub struct AuthorFactory;

impl AuthorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Author> {
        create!(Author {
            name: fake.unique().name(),
            bio: None::<String>,
        })
    }
}
