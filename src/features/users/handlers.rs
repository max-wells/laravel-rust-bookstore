use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use strum::VariantArray as _;

use crate::features::users::dto::UpdateRole;
use crate::features::users::policy::UserPolicy;
use crate::features::users::role::Role;
use crate::features::users::user::User;
use crate::http::toast;

const USERS_PER_PAGE: u64 = 20;

pub async fn index(admin: Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .order_by(User::created_at.desc())
        .order_by(User::id.desc())
        .paginate(USERS_PER_PAGE)
        .await?;

    Ok(inertia::render(
        "users/index",
        props! { users, roles => Role::VARIANTS },
    ))
}

/// `UpdateRole` already ran `UserPolicy::update_role` against the `{user}` in the URL.
pub async fn update(mut user: User, Valid(input): Valid<UpdateRole>) -> laravel::Result<Redirect> {
    update!(user { role: input.role }).await?;

    toast(format!("{} now has the {} role.", user.name, user.role))?;

    Ok(Redirect::back())
}
