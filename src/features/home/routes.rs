use laravel::prelude::*;

use crate::features::home::handlers;

pub fn public(route: &mut Router) {
    route.get("/", handlers::show);
}
