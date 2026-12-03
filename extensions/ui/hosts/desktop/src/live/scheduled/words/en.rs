//! The Scheduled host side's words in English.

use super::ScheduledHostWords;

#[must_use]
pub(super) const fn text(key: ScheduledHostWords) -> &'static str {
    match key {
        ScheduledHostWords::NotChanged => "The scheduled task was not changed",
        ScheduledHostWords::NotRun => "The task did not start",
        ScheduledHostWords::CredentialNotChanged => "The credential was not changed",
        ScheduledHostWords::Withheld => {
            "No instance is signed in to reach Cloud. Sign in again, then retry."
        },
        ScheduledHostWords::Detached => {
            "The task store is not open yet. Wait a moment, then retry."
        },
        ScheduledHostWords::Store => {
            "The task could not be written on this computer. Check the free disk space, then retry."
        },
        ScheduledHostWords::Gone => "This task is no longer here. The list has been read again.",
        ScheduledHostWords::Cloud => "Cloud did not answer the request. Try again in a moment.",
        ScheduledHostWords::LocalRun => {
            "Running a task on this computer on demand is not available yet. It runs at its next scheduled time."
        },
        ScheduledHostWords::GrantKind => {
            "A server credential is granted from the task form, where its server is named."
        },
        ScheduledHostWords::Reserved => {
            "That name is kept for the Cloud access. Choose another name."
        },
        ScheduledHostWords::OtherKind => {
            "A credential with this name is of another kind. Choose another name."
        },
        ScheduledHostWords::Taken => {
            "A credential with this name already exists. Replace it or choose another name."
        },
        ScheduledHostWords::Rejected => {
            "Cloud did not accept this value. Check it, then save again."
        },
        ScheduledHostWords::Invalid => {
            "Some fields need attention. Check the name and the value, then save again."
        },
        ScheduledHostWords::CronCount => {
            "The schedule needs five fields: minute, hour, day, month and weekday."
        },
        ScheduledHostWords::CronMinute => {
            "The minute field of the schedule cannot be read. Use 0 to 59."
        },
        ScheduledHostWords::CronHour => {
            "The hour field of the schedule cannot be read. Use 0 to 23."
        },
        ScheduledHostWords::CronDay => "The day field of the schedule cannot be read. Use 1 to 31.",
        ScheduledHostWords::CronMonth => {
            "The month field of the schedule cannot be read. Use 1 to 12."
        },
        ScheduledHostWords::CronWeekday => {
            "The weekday field of the schedule cannot be read. Use 0 to 6, Sunday first."
        },
        ScheduledHostWords::CronNever => {
            "This schedule never comes round. Pick a day that exists in the month."
        },
        ScheduledHostWords::Zone => "The time zone is not known. Pick one from the list.",
        ScheduledHostWords::ThisComputer => "This computer",
        ScheduledHostWords::Copy => "{{name}} (copy)",
        ScheduledHostWords::ShowRuns => "Runs",
        ScheduledHostWords::ShowPlans => "Plans",
        ScheduledHostWords::PagesGroup => "Other Scheduled pages",
        ScheduledHostWords::NotConnected => {
            "Not connected to Cloud. Sign in to an instance, then retry."
        },
    }
}
