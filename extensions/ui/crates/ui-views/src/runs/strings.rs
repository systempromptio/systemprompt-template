//! Every word the run pages show, so the view bodies hold none.

use systemprompt_screens::governance::Ago;

use crate::governance::ago_words;

pub(crate) const RETRY: &str = "Try again";
pub(crate) const AGENTS: &str = "Agents";
pub(crate) const AGENTS_EMPTY: &str = "No agents are offered to this account.";
pub(crate) const AGENTS_FAILED: &str = "Agents unavailable";
pub(crate) const AGENT_CHOSEN: &str = "Chosen";
pub(crate) const OUTPUTS: &str = "Outputs";
pub(crate) const OUTPUTS_EMPTY: &str = "This run has produced no outputs.";
pub(crate) const OUTPUTS_FAILED: &str = "Outputs unavailable";
pub(crate) const START: &str = "Start a run";
pub(crate) const START_ACTION: &str = "Start";
pub(crate) const STARTING: &str = "Starting";
pub(crate) const AGENT: &str = "Agent";
pub(crate) const MODE: &str = "Mode";
pub(crate) const MODE_REMOTE: &str = "Remote, on the instance";
pub(crate) const MODE_CHECKING: &str = "Checking whether the instance runs it";
pub(crate) const PROMPT: &str = "What should it do?";
pub(crate) const REPOSITORY: &str = "Repository address (optional)";
pub(crate) const REPOSITORY_HINT: &str = "An https address with no user name or password in it.";
pub(crate) const GIT_REF: &str = "Branch or tag";
pub(crate) const NO_AGENT: &str = "Choose an agent first.";
pub(crate) const ADDRESS_FAULT: &str = "That repository address carries a credential, so it was not sent. Remove the user name and password.";
pub(crate) const STARTED: &str = "Started";
pub(crate) const OPEN_RUN: &str = "Open the run";
pub(crate) const CANCEL_TITLE: &str = "Cancel this run";
pub(crate) const CANCEL_BODY: &str =
    "It stops now and cannot be resumed. What it did so far is kept.";
pub(crate) const KEEP: &str = "Keep running";
pub(crate) const CANCEL_RUN: &str = "Cancel run";
pub(crate) const CANCELLING: &str = "Cancelling";
pub(crate) const SCHEDULES: &str = "Schedules";
pub(crate) const SCHEDULES_EMPTY: &str = "No schedules yet.";
pub(crate) const SCHEDULES_FAILED: &str = "Schedules unavailable";
pub(crate) const NEW_SCHEDULE: &str = "New schedule";
pub(crate) const CREATE: &str = "Create";
pub(crate) const CREATING: &str = "Creating";
pub(crate) const CLOSE: &str = "Close";
pub(crate) const NAME: &str = "Name";
pub(crate) const CRON: &str = "When it runs (cron)";
pub(crate) const CRON_HINT: &str = "Five fields: minute, hour, day, month, weekday.";
pub(crate) const PAUSE: &str = "Pause";
pub(crate) const RESUME: &str = "Resume";
pub(crate) const RUN_NOW: &str = "Run now";
pub(crate) const ACTIVE: &str = "Active";

#[must_use]
pub(crate) fn started(title: &str) -> String {
    format!("{STARTED}: {title}")
}

#[must_use]
pub(crate) fn saved(name: &str) -> String {
    format!("Saved {name}")
}

#[must_use]
pub(crate) fn fired(name: &str) -> String {
    format!("{name} started a run")
}

#[must_use]
pub(crate) fn refused(cause: &str) -> String {
    format!("Not changed: {cause}")
}

#[must_use]
pub(crate) fn next(at: &str) -> String {
    format!("Next {at}")
}

#[must_use]
pub(crate) fn last(ago: Ago) -> String {
    format!("Last ran {}", ago_words(ago))
}

#[must_use]
pub(crate) fn output_label(tool: &str, ago: Ago) -> String {
    format!("{tool}, {}", ago_words(ago))
}

#[must_use]
pub(crate) fn agent_label(name: &str, chosen: bool) -> String {
    if chosen {
        format!("{name}, {AGENT_CHOSEN}")
    } else {
        name.to_owned()
    }
}
