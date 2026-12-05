use app::features::home::handlers;
use laravel::testing::prelude::*;

const UNKNOWN_URL: &str = "/no-such-page";

#[laravel::test]
async fn guests_see_the_home_page(app: Application) -> laravel::Result<()> {
    app.get(route!(handlers::show)?)
        .await
        .assert_inertia()
        .component("home");

    Ok(())
}

#[laravel::test]
async fn unknown_pages_are_not_found_even_for_guests(app: Application) -> laravel::Result<()> {
    app.get(UNKNOWN_URL).await.assert_not_found();

    Ok(())
}
