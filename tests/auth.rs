use app::features::auth::handlers;
use app::features::books::handlers as catalog;
use app::features::home::handlers as home;
use app::features::users::user::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_log_in_with_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(handlers::login)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(catalog::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_keeps_the_visitor_a_guest(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(handlers::login)?)
        .form([("email", user.email.as_str()), ("password", "not-the-password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(handlers::logout)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(home::show)?)
        .assert_guest();

    Ok(())
}
