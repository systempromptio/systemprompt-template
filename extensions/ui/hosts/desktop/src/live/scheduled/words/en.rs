//! The Scheduled host side's words in English.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "This computer",
        ScheduledHostWords::ShowRuns => "Runs",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Other Scheduled pages",
        ScheduledHostWords::NotConnected => {
            "Not connected to Cloud. Sign in to an instance, then retry."
        },
    }
}
