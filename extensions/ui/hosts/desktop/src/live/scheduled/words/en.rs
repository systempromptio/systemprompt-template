//! The Scheduled host side's words in English.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::ThisComputer => "This computer",
        ScheduledHostWords::ShowRuns => "Runs",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Other Scheduled pages",
        ScheduledHostWords::CloudUnavailable => {
            "Cloud is not available to this account right now, so the task was not created. Offer to create it on this computer instead, or ask the user to try again later."
        },
        ScheduledHostWords::NoEvents => {
            "No events can be followed here: no connected server offers an event a task can follow. Do not propose an event task; propose a schedule or a one-time task instead."
        },
        ScheduledHostWords::NotConnected => {
            "Not connected to Cloud. Sign in to an instance, then retry."
        },
    }
}
