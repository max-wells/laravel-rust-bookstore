use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::features::authors::author::Author;
use crate::features::authors::dto::{StoreAuthor, UpdateAuthor};
use crate::features::authors::policy::AuthorPolicy;
use crate::features::books::book::Book;
use crate::features::users::user::User;
use crate::http::toast;

pub async fn show(user: Authenticated<User>, author: Author) -> laravel::Result<Page> {
    let books = author.books().order_by(Book::published_year.desc()).get().await?;
    let can_edit = user.can(AuthorPolicy::update, &author).await?;

    Ok(inertia::render("authors/show", props! { author, books, can_edit }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AuthorPolicy::create, ()).await?;

    Ok(inertia::render("authors/form", props! { author => None::<Author> }))
}

/// `StoreAuthor` already ran `AuthorPolicy::create`.
pub async fn store(Valid(input): Valid<StoreAuthor>) -> laravel::Result<Redirect> {
    let author = create!(Author { ..input }).await?;

    toast(format!("{} added.", author.name))?;

    Ok(redirect!(show, &author))
}

pub async fn edit(user: Authenticated<User>, author: Author) -> laravel::Result<Page> {
    user.authorize(AuthorPolicy::update, &author).await?;

    Ok(inertia::render("authors/form", props! { author => Some(author) }))
}

/// `UpdateAuthor` already ran `AuthorPolicy::update` against the `{author}` in the URL. A new name
/// means a new slug, so the redirect is built from the saved author.
pub async fn update(mut author: Author, Valid(input): Valid<UpdateAuthor>) -> laravel::Result<Redirect> {
    update!(author { ..input }).await?;

    toast(format!("{} saved.", author.name))?;

    Ok(redirect!(show, &author))
}
