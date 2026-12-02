//! Every word the working pane, the subject chip and the proposal review
//! show, so the view bodies hold none.

pub(crate) const WORK_PANE: &str = "Working pane";
pub(crate) const BACK: &str = "Back";
pub(crate) const FORWARD: &str = "Forward";
pub(crate) const CLOSE_PANE: &str = "Close the working pane";
pub(crate) const ASK_ABOUT: &str = "Ask about this";
pub(crate) const OPEN_IN_PANE: &str = "Open in the working pane";
pub(crate) const EMPTY: &str =
    "Open a document, a fact, a decision or a change and it shows here beside the conversation.";
pub(crate) const WORKING_ON: &str = "Working on";
pub(crate) const SHOW_IN_PANE: &str = "Shows it in the working pane";
pub(crate) const BACK_TO_CONVERSATION: &str = "Back to the conversation";

pub(crate) const SHOW_SIDEBAR: &str = "Show sidebar";
pub(crate) const HIDE_SIDEBAR: &str = "Hide sidebar";
pub(crate) const SHOW_PANE: &str = "Show the working pane";
pub(crate) const HIDE_PANE: &str = "Hide the working pane";
pub(crate) const RESIZE_SIDEBAR: &str = "Resize the sidebar";
pub(crate) const RESIZE_PANE: &str = "Resize the working pane";
pub(crate) const CMD_TOGGLE_PANE: &str = "Working pane visibility";
pub(crate) const CMD_BACK: &str = "Back in the working pane";
pub(crate) const CMD_FORWARD: &str = "Forward in the working pane";
pub(crate) const CMD_CLEAR_BINDING: &str = "Stop working on the subject";

pub(crate) const INBOX: &str = "Inbox";
pub(crate) const DRIVE: &str = "Drive";
pub(crate) const BRAIN: &str = "Brain";
pub(crate) const GOVERNANCE: &str = "Governance";
pub(crate) const SESSION_DETAILS: &str = "Session details";

pub(crate) const PROPOSALS: &str = "Proposed changes";
pub(crate) const ACCEPT: &str = "Accept";
pub(crate) const REJECT: &str = "Reject";
pub(crate) const ACCEPT_ALL: &str = "Accept all";
pub(crate) const RELOAD: &str = "Reload";
pub(crate) const CONFLICT: &str = "The document changed since this was proposed";
pub(crate) const FAILED: &str = "This change did not apply";
pub(crate) const CHANGED_LINES: &str = "Changed lines";

#[must_use]
pub(crate) fn open_in_pane(name: &str) -> String {
    format!("Open {name}")
}

#[must_use]
pub(crate) fn working_on(title: &str) -> String {
    format!("{WORKING_ON} {title}")
}

#[must_use]
pub(crate) fn stop_working_on(title: &str) -> String {
    format!("Stop working on {title}")
}

#[must_use]
pub(crate) fn proposed_changes(n: usize) -> String {
    if n == 1 {
        "1 proposed change".to_owned()
    } else {
        format!("{n} proposed changes")
    }
}

#[must_use]
pub(crate) fn accept_all(n: usize) -> String {
    format!("Accept all {n} proposed changes")
}

// Why: who proposed a change, and when; an agent says so, so a reader
// tells an agent's edit from a person's.
#[must_use]
pub(crate) fn author(name: &str, agent: bool, opened: &str) -> String {
    if agent {
        format!("{name} (agent), {opened}")
    } else {
        format!("{name}, {opened}")
    }
}

#[must_use]
pub(crate) fn change_from(name: &str) -> String {
    format!("Change proposed by {name}")
}

#[must_use]
pub(crate) fn accept_from(name: &str) -> String {
    format!("Accept the change from {name}")
}

#[must_use]
pub(crate) fn reject_from(name: &str) -> String {
    format!("Reject the change from {name}")
}

#[must_use]
pub(crate) fn reason(lead: &str, why: &str) -> String {
    format!("{lead}: {why}")
}

#[must_use]
pub(crate) fn inserted(text: &str) -> String {
    format!("Added: {text}")
}

#[must_use]
pub(crate) fn deleted(text: &str) -> String {
    format!("Removed: {text}")
}

#[must_use]
pub(crate) fn unchanged(text: &str) -> String {
    format!("Unchanged: {text}")
}
