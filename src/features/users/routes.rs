use laravel::prelude::*;
use laravel::routing::resource;

use crate::features::users::handlers as users;

/// `/admin/users` and `/admin/users/{user}`. The only thing an admin updates on a user is their
/// role, so it is the resource's plain `update`. `UserPolicy` keeps both to admins.
pub fn authenticated(route: &mut Router) {
    route.prefix("/admin").group(|route| {
        resource!(users::{index, update});
    });
}
