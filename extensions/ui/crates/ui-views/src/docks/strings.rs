//! Every word the docks show, so the view bodies hold none.

pub(crate) const DOCK: &str = "Waiting for you";
pub(crate) const QUESTION: &str = "Question from the assistant";
pub(crate) const ANSWER: &str = "Answer";
pub(crate) const NEXT_QUESTION: &str = "Next question";
pub(crate) const SKIP: &str = "Skip";
pub(crate) const SENDING: &str = "Sending your answer";
pub(crate) const SKIPPING: &str = "Skipping the question";
pub(crate) const OWN_ANSWER: &str = "Your own answer";
pub(crate) const OWN_PLACEHOLDER: &str = "Or type your own answer";
pub(crate) const OPTIONS: &str = "Options";
pub(crate) const OFFLINE: &str = "Your answer is kept and sent when the connection returns.";
pub(crate) const REFUSED_TITLE: &str = "Unrecorded answer";
pub(crate) const NEXT_ANSWER: &str = "Answer again, or skip the question.";
pub(crate) const SHOW: &str = "Show";
pub(crate) const BRING_FORWARD: &str = "Bring a waiting request forward";
pub(crate) const HIDE: &str = "Lower the waiting request";
pub(crate) const UNHIDE: &str = "Show the waiting request";
pub(crate) const FOCUS: &str = "Go to the waiting request";
pub(crate) const APPROVE_HEAD: &str = "Approve the waiting request";
pub(crate) const DENY_HEAD: &str = "Deny the waiting request";
pub(crate) const PERMISSION_TITLE: &str = "Permission required";
pub(crate) const DENY: &str = "Deny";
pub(crate) const DENY_WITH_REASON: &str = "Deny with reason";
pub(crate) const ALLOW_ONCE: &str = "Allow once";
pub(crate) const ALLOW_ALWAYS: &str = "Always allow";
pub(crate) const CONFIRM_ALWAYS: &str = "Confirm";
pub(crate) const CANCEL: &str = "Cancel";
pub(crate) const BACK: &str = "Back";
pub(crate) const REASON: &str = "Reason for denying";
pub(crate) const REASON_PLACEHOLDER: &str = "Tell the assistant what to do instead";
pub(crate) const QUEUED: &str = "Queued, not sent: it sends when the connection returns. If the request lapses first, the call does not run.";
pub(crate) const NEXT_APPROVAL: &str = "Allow or deny it again.";
pub(crate) const PREVIOUS: &str = "Previous";
pub(crate) const NEXT: &str = "Next";
pub(crate) const PREVIOUS_NAMED: &str = "Previous waiting request";
pub(crate) const NEXT_NAMED: &str = "Next waiting request";
pub(crate) const EXPAND: &str = "Show more";
pub(crate) const COLLAPSE: &str = "Show less";
pub(crate) const TOGGLE_EXPAND: &str = "Show more or less of the waiting request";
pub(crate) const SIGN_IN_TITLE: &str = "Sign-in expired";
pub(crate) const SIGN_IN: &str = "Sign in again";
pub(crate) const OFFLINE_TITLE: &str = "No connection";
pub(crate) const OFFLINE_SAVED: &str = "Your work is saved on this device.";
pub(crate) const OFFLINE_UNSAVED: &str = "Nothing has been saved since the connection dropped.";
pub(crate) const KEEP_WRITING: &str = "Keep writing";
pub(crate) const RETRY: &str = "Retry";
pub(crate) const RETRYING: &str = "Retrying";
pub(crate) const RETRY_CONNECTION: &str = "Retry the connection";
pub(crate) const RETRY_SEND: &str = "Retry the failed send";
pub(crate) const SEND_FAILED_TITLE: &str = "Unsent message";
pub(crate) const NEXT_SEND: &str = "Retry, or edit the draft and send it again.";
pub(crate) const EDIT_DRAFT: &str = "Edit draft";
pub(crate) const DISCARD: &str = "Discard";
pub(crate) const DISCARD_DRAFT: &str = "Discard the draft that did not send";
pub(crate) const REVIEW_TITLE: &str = "Reverted session";
pub(crate) const REVERTED: &str =
    "Reverted to an earlier message. Sending a message makes it final.";
pub(crate) const RESTORE: &str = "Restore";
pub(crate) const RESTORING: &str = "Restoring the session";
pub(crate) const NEXT_RESTORE: &str = "Restore again, or keep writing to make the revert final.";
pub(crate) const WRITE_ANYWAY: &str = "Keep writing";
pub(crate) const SIGN_IN_PALETTE: &str = "Sign in again to the instance";
pub(crate) const EDIT_DRAFT_PALETTE: &str = "Edit the draft that did not send";
pub(crate) const RESTORE_PALETTE: &str = "Restore the reverted session";
pub(crate) const SKIP_PALETTE: &str = "Skip the waiting question";
pub(crate) const WIDEN_PALETTE: &str = "Always allow the waiting request";
pub(crate) const REASON_PALETTE: &str = "Deny the waiting request with a reason";

#[must_use]
pub(crate) fn allow_named(title: &str) -> String {
    format!("{ALLOW_ONCE}: {title}")
}

#[must_use]
pub(crate) fn deny_named(title: &str) -> String {
    format!("{DENY}: {title}")
}

#[must_use]
pub(crate) fn always_named(root: &str) -> String {
    format!("Always allow under {root}")
}

#[must_use]
pub(crate) fn widens(permission: &str) -> String {
    format!("Allow every {permission} request under this rule from now on, without asking?")
}

// Why: the card's own rule fact, so the dock adds no line of its own.
#[must_use]
pub(crate) fn rule(permission: &str) -> String {
    format!("Your {permission} rule")
}

#[must_use]
pub(crate) fn of(at: usize, total: usize) -> String {
    format!("Question {at} of {total}")
}

// Why: the held request's place in the queue, from 1.
#[must_use]
pub(crate) fn place(at: usize, total: usize) -> String {
    format!("{at} of {total}")
}

#[must_use]
pub(crate) fn announce_approval(title: &str) -> String {
    format!("Approval needed: {title}")
}

#[must_use]
pub(crate) fn announce_question(question: &str) -> String {
    format!("The assistant asks: {question}")
}

#[must_use]
pub(crate) fn announce_notice(title: &str) -> String {
    format!("Notice: {title}")
}

// Why: a new head announces with its place, so a person who hears it
// knows how many more wait.
#[must_use]
pub(crate) fn announce_place(words: &str, at: usize, total: usize) -> String {
    if total > 1 {
        format!("{words}, {} waiting", place(at, total))
    } else {
        words.to_owned()
    }
}

#[must_use]
pub(crate) fn sign_in_body(instance: Option<&str>) -> String {
    instance.map_or_else(
        || "Your sign-in has expired. Sign in again to keep working.".to_owned(),
        |name| format!("Your sign-in to {name} has expired. Sign in again to keep working."),
    )
}

#[must_use]
pub(crate) fn queued_actions(n: usize) -> Option<String> {
    match n {
        0 => None,
        1 => Some("1 action waits to send when the connection returns.".to_owned()),
        n => Some(format!(
            "{n} actions wait to send when the connection returns."
        )),
    }
}

#[must_use]
pub(crate) fn lowered_offline(queued: usize) -> String {
    match queued {
        0 => "No connection. You can keep writing.".to_owned(),
        n => format!("No connection. {n} waiting to send."),
    }
}
