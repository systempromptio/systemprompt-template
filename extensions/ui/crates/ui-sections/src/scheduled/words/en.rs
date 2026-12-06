//! What the Scheduled section says in English.

use super::ScheduledSay;

#[must_use]
pub(super) const fn text(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::NotChanged => "The change was not saved",
        ScheduledSay::NotRun => "The task did not start",
        ScheduledSay::CredentialNotChanged => "The credential was not changed",
        ScheduledSay::Unreachable => {
            "No instance is signed in to reach Cloud. Sign in again, then retry."
        },
        ScheduledSay::Detached => "The task store is not open yet. Wait a moment, then retry.",
        ScheduledSay::Store => {
            "The task could not be written on this computer. Check the free disk space, then retry."
        },
        ScheduledSay::Gone => "This task is no longer here. The list has been read again.",
        ScheduledSay::Cloud => "Cloud did not answer the request. Try again in a moment.",
        ScheduledSay::LocalRun => {
            "Running a task on this computer on demand is not available yet. It runs at its next scheduled time."
        },
        ScheduledSay::GrantKind => {
            "A server credential is granted from the task form, where its server is named."
        },
        ScheduledSay::Reserved => "That name is kept for the Cloud access. Choose another name.",
        ScheduledSay::OtherKind => {
            "A credential with this name is of another kind. Choose another name."
        },
        ScheduledSay::Taken => {
            "A credential with this name already exists. Replace it or choose another name."
        },
        ScheduledSay::Rejected => "Cloud did not accept this value. Check it, then save again.",
        ScheduledSay::Invalid => {
            "Some fields need attention. Check the name and the value, then save again."
        },
        ScheduledSay::CronCount => {
            "The schedule needs five fields: minute, hour, day, month and weekday."
        },
        ScheduledSay::CronMinute => "The minute field of the schedule cannot be read. Use 0 to 59.",
        ScheduledSay::CronHour => "The hour field of the schedule cannot be read. Use 0 to 23.",
        ScheduledSay::CronDay => "The day field of the schedule cannot be read. Use 1 to 31.",
        ScheduledSay::CronMonth => "The month field of the schedule cannot be read. Use 1 to 12.",
        ScheduledSay::CronWeekday => {
            "The weekday field of the schedule cannot be read. Use 0 to 6, Sunday first."
        },
        ScheduledSay::CronNever => {
            "This schedule never comes round. Pick a day that exists in the month."
        },
        ScheduledSay::Zone => "The time zone is not known. Pick one from the list.",
        ScheduledSay::Copy => "{{name}} (copy)",
        ScheduledSay::NotOpened => "The page could not be opened",
        other => more(other),
    }
}

const fn more(key: ScheduledSay) -> &'static str {
    match key {
        ScheduledSay::WithheldHere => "{{what}} is not available on this device yet.",
        ScheduledSay::CanEdit => "Editing a task",
        ScheduledSay::CanDelete => "Deleting a task",
        ScheduledSay::CanDuplicate => "Duplicating a task",
        ScheduledSay::CanMove => "Moving a task to this device",
        ScheduledSay::CanCredentials => "Managing credentials",
        ScheduledSay::CanRuns => "The run history",
        ScheduledSay::CanZone => "Choosing a time zone",
        ScheduledSay::CanUnscheduled => "A task with no repeating schedule",
        ScheduledSay::CanModel => "Choosing a model",
        ScheduledSay::CanIo => "Inputs and outputs",
        ScheduledSay::CanStartPaused => "Creating a task that starts paused",
        ScheduledSay::CanChat => "Creating a task in a chat",
        ScheduledSay::InstanceSignIn => {
            "The instance no longer accepts this sign-in. Sign in again."
        },
        ScheduledSay::InstanceForbidden => "The instance does not allow this for you.",
        ScheduledSay::InstancePolicy => {
            "A policy of the instance refused this. Ask your administrator."
        },
        ScheduledSay::InstanceGone => {
            "The instance no longer has this. The list has been read again."
        },
        ScheduledSay::InstanceLimit => "A limit of the instance refused this.",
        ScheduledSay::InstanceTooOld => "This app is older than the instance accepts. Update it.",
        ScheduledSay::InstanceNetwork => {
            "The instance could not be reached. Check the connection, then retry."
        },
        ScheduledSay::InstanceStatus => {
            "The instance answered with an error ({{status}}). Try again."
        },
        ScheduledSay::InstanceAnswer => {
            "The instance answered in a way this app does not read. Try again."
        },
        _ => "",
    }
}
