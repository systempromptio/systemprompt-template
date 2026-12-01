//! Every word the docks show, so the view bodies hold none.

pub const DOCK: &str = "Waiting for you";
pub const QUESTION: &str = "Question from the assistant";
pub const ANSWER: &str = "Answer";
pub const NEXT_QUESTION: &str = "Next question";
pub const SKIP: &str = "Skip";
pub const SENDING: &str = "Sending your answer";
pub const SKIPPING: &str = "Skipping the question";
pub const OWN_ANSWER: &str = "Your own answer";
pub const OWN_PLACEHOLDER: &str = "Or type your own answer";
pub const OPTIONS: &str = "Options";
pub const OFFLINE: &str = "Your answer is kept and sent when the connection returns.";
pub const REFUSED_TITLE: &str = "Unrecorded answer";
pub const NEXT_ANSWER: &str = "Answer again, or skip the question.";
pub const SHOW: &str = "Show";
pub const BRING_FORWARD: &str = "Bring a waiting request forward";
pub const HIDE: &str = "Lower the waiting request";
pub const UNHIDE: &str = "Show the waiting request";
pub const FOCUS: &str = "Go to the waiting request";
pub const APPROVE_HEAD: &str = "Approve the waiting request";
pub const DENY_HEAD: &str = "Deny the waiting request";
pub const PERMISSION_TITLE: &str = "Permission required";
pub const DENY: &str = "Deny";
pub const DENY_WITH_REASON: &str = "Deny with reason";
pub const ALLOW_ONCE: &str = "Allow once";
pub const ALLOW_ALWAYS: &str = "Always allow";
pub const CONFIRM_ALWAYS: &str = "Confirm";
pub const CANCEL: &str = "Cancel";
pub const BACK: &str = "Back";
pub const REASON: &str = "Reason for denying";
pub const REASON_PLACEHOLDER: &str = "Tell the assistant what to do instead";
pub const QUEUED: &str = "Queued, not sent: it sends when the connection returns. If the request lapses first, the call does not run.";
pub const NEXT_APPROVAL: &str = "Allow or deny it again.";
pub const PREVIOUS: &str = "Previous";
pub const NEXT: &str = "Next";
pub const PREVIOUS_NAMED: &str = "Previous waiting request";
pub const NEXT_NAMED: &str = "Next waiting request";
pub const EXPAND: &str = "Show more";
pub const COLLAPSE: &str = "Show less";
pub const TOGGLE_EXPAND: &str = "Show more or less of the waiting request";
pub const SIGN_IN_TITLE: &str = "Sign-in expired";
pub const SIGN_IN: &str = "Sign in again";
pub const OFFLINE_TITLE: &str = "No connection";
pub const OFFLINE_SAVED: &str = "Your work is saved on this device.";
pub const OFFLINE_UNSAVED: &str = "Nothing has been saved since the connection dropped.";
pub const KEEP_WRITING: &str = "Keep writing";
pub const RETRY: &str = "Retry";
pub const RETRYING: &str = "Retrying";
pub const RETRY_CONNECTION: &str = "Retry the connection";
pub const RETRY_SEND: &str = "Retry the failed send";
pub const SEND_FAILED_TITLE: &str = "Unsent message";
pub const NEXT_SEND: &str = "Retry, or edit the draft and send it again.";
pub const EDIT_DRAFT: &str = "Edit draft";
pub const DISCARD: &str = "Discard";
pub const DISCARD_DRAFT: &str = "Discard the draft that did not send";
pub const REVIEW_TITLE: &str = "Reverted session";
pub const REVERTED: &str = "Reverted to an earlier message. Sending a message makes it final.";
pub const RESTORE: &str = "Restore";
pub const RESTORING: &str = "Restoring the session";
pub const NEXT_RESTORE: &str = "Restore again, or keep writing to make the revert final.";
pub const WRITE_ANYWAY: &str = "Keep writing";
pub const SIGN_IN_PALETTE: &str = "Sign in again to the instance";
pub const EDIT_DRAFT_PALETTE: &str = "Edit the draft that did not send";
pub const RESTORE_PALETTE: &str = "Restore the reverted session";
pub const SKIP_PALETTE: &str = "Skip the waiting question";
pub const WIDEN_PALETTE: &str = "Always allow the waiting request";
pub const REASON_PALETTE: &str = "Deny the waiting request with a reason";

#[must_use]
pub fn allow_named(title: &str) -> String {
    format!("{ALLOW_ONCE}: {title}")
}

#[must_use]
pub fn deny_named(title: &str) -> String {
    format!("{DENY}: {title}")
}

#[must_use]
pub fn always_named(root: &str) -> String {
    format!("Always allow under {root}")
}

#[must_use]
pub fn widens(permission: &str) -> String {
    format!("Allow every {permission} request under this rule from now on, without asking?")
}

// Why: the card's own rule fact, so the dock adds no line of its own.
#[must_use]
pub fn rule(permission: &str) -> String {
    format!("Your {permission} rule")
}

#[must_use]
pub fn of(at: usize, total: usize) -> String {
    format!("Question {at} of {total}")
}

// Why: the held request's place in the queue, from 1.
#[must_use]
pub fn place(at: usize, total: usize) -> String {
    format!("{at} of {total}")
}

#[must_use]
pub fn announce_approval(title: &str) -> String {
    format!("Approval needed: {title}")
}

#[must_use]
pub fn announce_question(question: &str) -> String {
    format!("The assistant asks: {question}")
}

#[must_use]
pub fn announce_notice(title: &str) -> String {
    format!("Notice: {title}")
}

// Why: a new head announces with its place, so a person who hears it
// knows how many more wait.
#[must_use]
pub fn announce_place(words: &str, at: usize, total: usize) -> String {
    if total > 1 {
        format!("{words}, {} waiting", place(at, total))
    } else {
        words.to_owned()
    }
}

#[must_use]
pub fn sign_in_body(instance: Option<&str>) -> String {
    match instance {
        Some(name) => format!("Your sign-in to {name} has expired. Sign in again to keep working."),
        None => "Your sign-in has expired. Sign in again to keep working.".to_owned(),
    }
}

#[must_use]
pub fn queued_actions(n: usize) -> Option<String> {
    match n {
        0 => None,
        1 => Some("1 action waits to send when the connection returns.".to_owned()),
        n => Some(format!(
            "{n} actions wait to send when the connection returns."
        )),
    }
}

#[must_use]
pub fn lowered_offline(queued: usize) -> String {
    match queued {
        0 => "No connection. You can keep writing.".to_owned(),
        n => format!("No connection. {n} waiting to send."),
    }
}
