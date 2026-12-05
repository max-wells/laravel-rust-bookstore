use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::features::authors::author::Author;
use crate::features::books::book::Book;
use crate::features::books::dto::{BookForm, CatalogFilters, ReviewItem};
use crate::features::books::policy::BookPolicy;
use crate::features::reviews::policy::ReviewPolicy;
use crate::features::reviews::review::Review;
use crate::features::users::user::User;
use crate::http::toast;

const BOOKS_PER_PAGE: u64 = 8;

/* ---------------------------------------------------------- */
/*                 Catalog (any signed-in user)               */
/* ---------------------------------------------------------- */

#[laravel::auth::page(home)]
pub async fn index(Query(filters): Query<CatalogFilters>) -> laravel::Result<Page> {
    let books = Book::query()
        .with(Book::author)
        .with_count(Book::reviews)
        .with_avg(Book::reviews, Review::rating)
        .filter(
            filters
                .author
                .as_ref()
                .map(|slug| Book::author.exists_where(Author::slug.eq(slug))),
        )
        .filter(filters.q.as_ref().map(|term| Book::title.contains(term)))
        .order_by(Book::created_at.desc())
        .order_by(Book::id.desc())
        .paginate(BOOKS_PER_PAGE)
        .await?
        .appends(&filters);

    let authors = Author::query().scope(Author::alphabetical).get().await?;

    Ok(inertia::render("books/index", props! { books, authors, filters }))
}

pub async fn show(user: Authenticated<User>, mut book: Book) -> laravel::Result<Page> {
    book.load(Book::author).await?;
    book.load_count(Book::reviews).await?;
    book.load_avg(Book::reviews, Review::rating).await?;

    let reviews = book
        .reviews()
        .with(Review::user)
        .order_by(Review::created_at.desc())
        .get()
        .await?;

    let mut items = Vec::with_capacity(reviews.len());
    for review in reviews {
        items.push(ReviewItem {
            can_delete: user.can(ReviewPolicy::delete, &review).await?,
            reviewer: review.user.name.clone(),
            id: review.id,
            rating: review.rating,
            body: review.body,
            created_at: review.created_at,
        });
    }

    let can_review = user.can(ReviewPolicy::create, &book).await?;
    let can_edit = user.can(BookPolicy::update, &book).await?;
    let can_delete = user.can(BookPolicy::delete, &book).await?;

    Ok(inertia::render(
        "books/show",
        props! { book, reviews => items, can_review, can_edit, can_delete },
    ))
}

/* ---------------------------------------------------------- */
/*                      Manage (admins)                       */
/* ---------------------------------------------------------- */

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(BookPolicy::create, ()).await?;

    let authors = Author::query().scope(Author::alphabetical).get().await?;

    Ok(inertia::render("books/form", props! { book => None::<Book>, authors }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<BookForm>) -> laravel::Result<Redirect> {
    user.authorize(BookPolicy::create, ()).await?;

    let book = create!(Book { ..input }).await?;

    toast(format!("{} added.", book.title))?;

    Ok(redirect!(show, &book))
}

pub async fn edit(user: Authenticated<User>, book: Book) -> laravel::Result<Page> {
    user.authorize(BookPolicy::update, &book).await?;

    let authors = Author::query().scope(Author::alphabetical).get().await?;

    Ok(inertia::render("books/form", props! { book => Some(book), authors }))
}

pub async fn update(
    user: Authenticated<User>,
    mut book: Book,
    Valid(input): Valid<BookForm>,
) -> laravel::Result<Redirect> {
    user.authorize(BookPolicy::update, &book).await?;

    update!(book { ..input }).await?;

    toast(format!("{} saved.", book.title))?;

    Ok(redirect!(show, &book))
}

pub async fn destroy(user: Authenticated<User>, book: Book) -> laravel::Result<Redirect> {
    user.authorize(BookPolicy::delete, &book).await?;

    let message = format!("{} deleted.", book.title);
    book.delete().await?;

    toast(message)?;

    Ok(redirect!(index))
}
