use laravel::prelude::*;

use crate::features::reviews::handlers;

pub fn authenticated(route: &mut Router) {
    route.post("/books/{book}/reviews", handlers::store);
    route.delete("/reviews/{review}", handlers::destroy);
}
