use laravel::auth::{Access, policy};

use crate::features::users::user::User;

pub struct UserPolicy;

/// No blanket admin override (`before`): even an admin may not change their own role.
#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update_role(user: &User, target: &User) -> Access {
        if !user.is_admin() {
            return Access::deny("Only admins can manage users.");
        }

        if user.id == target.id {
            return Access::deny("You cannot change your own role.");
        }

        Access::allow()
    }
}
