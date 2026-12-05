use laravel::auth::Authenticate;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::features::users::user::User;
use crate::http::HandleInertiaRequests;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                // Every web route needs a login unless `routes.rs` opts it out.
                web.append(Authenticate);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
