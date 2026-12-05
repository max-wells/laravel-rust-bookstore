use laravel::prelude::*;

use crate::features::auth::handlers;

pub fn guest(route: &mut Router) {
    route.get("/login", handlers::show_login);
    route.post("/login", handlers::login);
}

pub fn authenticated(route: &mut Router) {
    route.post("/logout", handlers::logout);
}
