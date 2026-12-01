//! Every word the working pane, the subject chip and the proposal review
//! show, so the view bodies hold none.

pub const WORK_PANE: &str = "Working pane";
pub const BACK: &str = "Back";
pub const FORWARD: &str = "Forward";
pub const CLOSE_PANE: &str = "Close the working pane";
pub const ASK_ABOUT: &str = "Ask about this";
pub const OPEN_IN_PANE: &str = "Open in the working pane";
pub const EMPTY: &str =
    "Open a document, a fact, a decision or a change and it shows here beside the conversation.";
pub const WORKING_ON: &str = "Working on";
pub const SHOW_IN_PANE: &str = "Shows it in the working pane";
pub const BACK_TO_CONVERSATION: &str = "Back to the conversation";

pub const SHOW_SIDEBAR: &str = "Show sidebar";
pub const HIDE_SIDEBAR: &str = "Hide sidebar";
pub const SHOW_PANE: &str = "Show the working pane";
pub const HIDE_PANE: &str = "Hide the working pane";
pub const RESIZE_SIDEBAR: &str = "Resize the sidebar";
pub const RESIZE_PANE: &str = "Resize the working pane";
pub const CMD_TOGGLE_PANE: &str = "Working pane visibility";
pub const CMD_BACK: &str = "Back in the working pane";
pub const CMD_FORWARD: &str = "Forward in the working pane";
pub const CMD_CLEAR_BINDING: &str = "Stop working on the subject";

pub const INBOX: &str = "Inbox";
pub const DRIVE: &str = "Drive";
pub const BRAIN: &str = "Brain";
pub const GOVERNANCE: &str = "Governance";
pub const SESSION_DETAILS: &str = "Session details";

pub const PROPOSALS: &str = "Proposed changes";
pub const ACCEPT: &str = "Accept";
pub const REJECT: &str = "Reject";
pub const ACCEPT_ALL: &str = "Accept all";
pub const RELOAD: &str = "Reload";
pub const CONFLICT: &str = "The document changed since this was proposed";
pub const FAILED: &str = "This change did not apply";
pub const CHANGED_LINES: &str = "Changed lines";

#[must_use]
pub fn open_in_pane(name: &str) -> String {
    format!("Open {name}")
}

#[must_use]
pub fn working_on(title: &str) -> String {
    format!("{WORKING_ON} {title}")
}

#[must_use]
pub fn stop_working_on(title: &str) -> String {
    format!("Stop working on {title}")
}

#[must_use]
pub fn proposed_changes(n: usize) -> String {
    if n == 1 {
        "1 proposed change".to_owned()
    } else {
        format!("{n} proposed changes")
    }
}

#[must_use]
pub fn accept_all(n: usize) -> String {
    format!("Accept all {n} proposed changes")
}

// Why: who proposed a change, and when; an agent says so, so a reader
// tells an agent's edit from a person's.
#[must_use]
pub fn author(name: &str, agent: bool, opened: &str) -> String {
    if agent {
        format!("{name} (agent), {opened}")
    } else {
        format!("{name}, {opened}")
    }
}

#[must_use]
pub fn change_from(name: &str) -> String {
    format!("Change proposed by {name}")
}

#[must_use]
pub fn accept_from(name: &str) -> String {
    format!("Accept the change from {name}")
}

#[must_use]
pub fn reject_from(name: &str) -> String {
    format!("Reject the change from {name}")
}

#[must_use]
pub fn reason(lead: &str, why: &str) -> String {
    format!("{lead}: {why}")
}

#[must_use]
pub fn inserted(text: &str) -> String {
    format!("Added: {text}")
}

#[must_use]
pub fn deleted(text: &str) -> String {
    format!("Removed: {text}")
}

#[must_use]
pub fn unchanged(text: &str) -> String {
    format!("Unchanged: {text}")
}
