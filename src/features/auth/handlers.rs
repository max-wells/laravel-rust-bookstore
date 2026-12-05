use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::features::auth::dto::Login;
use crate::features::books::handlers as catalog;
use crate::features::home::handlers as home;
use crate::features::users::user::User;

const LOGIN_ATTEMPTS_PER_MINUTE: u32 = 5;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/login", props! {})
}

pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(LOGIN_ATTEMPTS_PER_MINUTE);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(err) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(err);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(catalog::index, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(home::show))
}
