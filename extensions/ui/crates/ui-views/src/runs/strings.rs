//! Every word the run pages show, so the view bodies hold none.

use systemprompt_screens::governance::Ago;

use crate::governance::ago_words;

pub const RETRY: &str = "Try again";
pub const AGENTS: &str = "Agents";
pub const AGENTS_EMPTY: &str = "No agents are offered to this account.";
pub const AGENTS_FAILED: &str = "Agents unavailable";
pub const AGENT_CHOSEN: &str = "Chosen";
pub const OUTPUTS: &str = "Outputs";
pub const OUTPUTS_EMPTY: &str = "This run has produced no outputs.";
pub const OUTPUTS_FAILED: &str = "Outputs unavailable";
pub const START: &str = "Start a run";
pub const START_ACTION: &str = "Start";
pub const STARTING: &str = "Starting";
pub const AGENT: &str = "Agent";
pub const MODE: &str = "Mode";
pub const MODE_REMOTE: &str = "Remote, on the instance";
pub const MODE_CHECKING: &str = "Checking whether the instance runs it";
pub const PROMPT: &str = "What should it do?";
pub const REPOSITORY: &str = "Repository address (optional)";
pub const REPOSITORY_HINT: &str = "An https address with no user name or password in it.";
pub const GIT_REF: &str = "Branch or tag";
pub const NO_AGENT: &str = "Choose an agent first.";
pub const ADDRESS_FAULT: &str = "That repository address carries a credential, so it was not sent. Remove the user name and password.";
pub const STARTED: &str = "Started";
pub const OPEN_RUN: &str = "Open the run";
pub const CANCEL_TITLE: &str = "Cancel this run?";
pub const CANCEL_BODY: &str = "It stops now and cannot be resumed. What it did so far is kept.";
pub const KEEP: &str = "Keep running";
pub const CANCEL_RUN: &str = "Cancel run";
pub const CANCELLING: &str = "Cancelling";
pub const SCHEDULES: &str = "Schedules";
pub const SCHEDULES_EMPTY: &str = "No schedules yet.";
pub const SCHEDULES_FAILED: &str = "Schedules unavailable";
pub const NEW_SCHEDULE: &str = "New schedule";
pub const CREATE: &str = "Create";
pub const CREATING: &str = "Creating";
pub const CLOSE: &str = "Close";
pub const NAME: &str = "Name";
pub const CRON: &str = "When it runs (cron)";
pub const CRON_HINT: &str = "Five fields: minute, hour, day, month, weekday.";
pub const PAUSE: &str = "Pause";
pub const RESUME: &str = "Resume";
pub const RUN_NOW: &str = "Run now";
pub const ACTIVE: &str = "Active";

#[must_use]
pub fn started(title: &str) -> String {
    format!("{STARTED}: {title}")
}

#[must_use]
pub fn saved(name: &str) -> String {
    format!("Saved {name}")
}

#[must_use]
pub fn fired(name: &str) -> String {
    format!("{name} started a run")
}

#[must_use]
pub fn refused(cause: &str) -> String {
    format!("Not changed: {cause}")
}

#[must_use]
pub fn next(at: &str) -> String {
    format!("Next {at}")
}

#[must_use]
pub fn last(ago: Ago) -> String {
    format!("Last ran {}", ago_words(ago))
}

#[must_use]
pub fn output_label(tool: &str, ago: Ago) -> String {
    format!("{tool}, {}", ago_words(ago))
}

#[must_use]
pub fn agent_label(name: &str, chosen: bool) -> String {
    if chosen {
        format!("{name}, {AGENT_CHOSEN}")
    } else {
        name.to_owned()
    }
}
