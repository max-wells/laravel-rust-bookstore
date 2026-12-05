use app::features::users::dto::UpdateRole;
use app::features::users::handlers;
use app::features::users::role::Role;
use app::features::users::user::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_admins_see_the_user_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get(route!(handlers::index)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get(route!(handlers::index)?).acting_as(&admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn admins_change_a_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.patch(route!(handlers::update, &user)?)
        .acting_as(&admin)
        .form(UpdateRole { role: Role::Admin })
        .await
        .assert_redirect();

    assert_eq!(User::find_or_fail(user.id).await?.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_change_their_own_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.patch(route!(handlers::update, &admin)?)
        .acting_as(&admin)
        .form(UpdateRole {
            role: Role::RegularUser,
        })
        .await
        .assert_forbidden();

    assert_eq!(User::find_or_fail(admin.id).await?.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_change_roles(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch(route!(handlers::update, &other)?)
        .acting_as(&user)
        .form(UpdateRole { role: Role::Admin })
        .await
        .assert_forbidden();

    assert_eq!(User::find_or_fail(other.id).await?.role, Role::RegularUser);

    Ok(())
}
