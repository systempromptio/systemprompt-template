//! The words of a build below the instance's floor: the two versions side by
//! side, the update offer and the update in flight.

pub(crate) const UPDATE: &str = "Get the update";
pub(crate) const UPDATE_TITLE: &str = "Update this app to sign in";
pub(crate) const UPDATING: &str = "Updating this app";
pub(crate) const THIS_APP: &str = "This app";
pub(crate) const INSTANCE_ACCEPTS: &str = "Instance accepts";
pub(crate) const CHECK_AGAIN: &str = "Check again";
pub(crate) const ASK_ADMIN: &str = "Ask your administrator for the update.";

// Why: the app restarts on its own once the installer has the update, so
// the step says so rather than offer a button.
#[must_use]
pub(crate) fn updating(percent: Option<u8>) -> String {
    percent.map_or_else(
        || "Fetching the update from your instance. The app restarts on its own.".to_owned(),
        |percent| {
            format!(
                "Downloading and checking the update ({percent}%). The app restarts on its own."
            )
        },
    )
}

#[must_use]
pub(crate) fn or_later(floor: &str) -> String {
    format!("{floor} or later")
}

#[must_use]
pub(crate) fn fact(label: &str, value: &str) -> String {
    format!("{label}: {value}")
}
