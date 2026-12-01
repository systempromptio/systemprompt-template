//! The words of the phone's update step, as the desktop's sign-in says them:
//! the phone links the components and not ui-views, so it keeps its own copy.

pub const UPDATE_TITLE: &str = "Update this app to sign in";
pub const THIS_APP: &str = "This app";
pub const ACCEPTS: &str = "The instance accepts";
pub const GET_UPDATE: &str = "Get the update";
pub const ASK_FOR_UPDATE: &str = "Ask your administrator for the update.";
pub const CHECK_AGAIN: &str = "Check again";
pub const OTHER: &str = "Use another instance";

#[must_use]
pub fn update_body(instance: &str) -> String {
    if instance.is_empty() {
        "This instance needs a newer version of this app.".to_owned()
    } else {
        format!("{instance} needs a newer version of this app.")
    }
}

#[must_use]
pub fn floor(floor: &str) -> String {
    format!("{floor} or later")
}
