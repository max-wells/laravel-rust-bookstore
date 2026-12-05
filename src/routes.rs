use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::features::{auth, authors, books, home, reviews, users};

/// Protected by default: `Authenticate` sits in the `web` group (see `app.rs`), so a new route
/// needs a login unless it opts out below. Signing in is not permission: handlers still check
/// their policy.
pub fn web(route: &mut Router) {
    route.without_middleware::<Authenticate>().group(|route| {
        home::routes::public(route);
        route.middleware(RedirectIfAuthenticated).group(auth::routes::guest);
    });

    auth::routes::authenticated(route);
    books::routes::authenticated(route);
    authors::routes::authenticated(route);
    reviews::routes::authenticated(route);
    users::routes::authenticated(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<Authenticate>()
        .without_middleware::<PreventRequestForgery>();
}
