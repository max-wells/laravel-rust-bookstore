use serde::Serialize;

use crate::features::users::policy::UserPolicy;
use crate::features::users::role::Role;

/// `Serialize` lets tests submit this exact struct, so the field names have one source.
#[laravel::input]
#[derive(Serialize)]
#[validate(authorize(UserPolicy::update_role, route("user")))]
pub struct UpdateRole {
    pub role: Role,
}
