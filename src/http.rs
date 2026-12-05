use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::features::books::policy::BookPolicy;
use crate::features::users::policy::UserPolicy;
use crate::features::users::user::User;

/// The flash key `resources/js/components/toast.tsx` listens to.
const TOAST_KEY: &str = "toast";

/// Flash a one-line confirmation for the next page.
pub fn toast<M: Into<String>>(message: M) -> laravel::Result<()> {
    inertia::flash(TOAST_KEY, message.into())
}

/// `auth` on every page. Mirrors `SharedProps.auth` in `resources/js/types/index.ts`.
#[derive(Serialize)]
struct SharedAuth {
    user: Option<User>,
    can: Abilities,
}

/// What the navigation may offer. Each handler still authorizes on its own.
#[derive(Serialize)]
struct Abilities {
    manage_books: bool,
    manage_users: bool,
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let auth = SharedAuth {
            user: request.user().await?,
            can: Abilities {
                manage_books: request.can(BookPolicy::create, ()).await?,
                manage_users: request.can(UserPolicy::view_any, ()).await?,
            },
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }
}
