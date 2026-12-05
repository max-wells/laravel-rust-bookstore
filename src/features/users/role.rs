use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use strum::{Display, VariantArray};

/// Who a user is. What each role may do lives in the policy of the slice it touches.
/// Stored and sent to the frontend in `snake_case` (`regular_user`); `Display` is the label for people.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, Display, VariantArray)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    #[default]
    #[strum(to_string = "Regular user")]
    RegularUser,
    Admin,
}
