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
pub const WAITING: &str = "Waiting requests";
pub const OFFLINE: &str = "Your answer is kept and sent when the connection returns.";
pub const REFUSED_TITLE: &str = "Unrecorded answer";
pub const NEXT_ANSWER: &str = "Answer again, or skip the question.";
pub const SHOW: &str = "Show";
pub const BRING_FORWARD: &str = "Bring a waiting request forward";
pub const HIDE: &str = "Lower the waiting request";
pub const UNHIDE: &str = "Show the waiting request";
pub const FOCUS: &str = "Go to the waiting request";
pub const APPROVE_HEAD: &str = "Approve the waiting request";
pub const PERMISSION_TITLE: &str = "Permission required";
pub const DENY: &str = "Deny";
pub const DENYING: &str = "Denying";
pub const ALLOW_ONCE: &str = "Allow once";
pub const ALLOW_ALWAYS: &str = "Allow always";
pub const ALWAYS_NAMED: &str = "Always allow requests like this";
pub const CANCEL: &str = "Cancel";
pub const QUEUED: &str = "Queued, not sent: it sends when the connection returns. If the request lapses first, the call does not run.";
pub const NEXT_APPROVAL: &str = "Allow or deny it again.";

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
    format!("Allow every {permission} request under this root from now on, without asking?")
}

#[must_use]
pub fn asked_by(agent: &str) -> String {
    format!("Asked by {agent}")
}
pub const DENY_HEAD: &str = "Deny the waiting request";

// Why: the card's own rule fact, so the dock adds no line of its own.
#[must_use]
pub fn rule(permission: &str) -> String {
    format!("Your {permission} rule")
}

// Why: the dock's one line counts what waits behind the head; the card's
// own heading names the request, so the dock adds no second label.
#[must_use]
pub fn heading(behind: usize) -> Option<String> {
    match behind {
        0 => None,
        1 => Some("1 more waiting".to_owned()),
        n => Some(format!("{n} more waiting")),
    }
}

#[must_use]
pub fn and_more(n: usize) -> String {
    format!("and {n} more")
}

#[must_use]
pub fn of(at: usize, total: usize) -> String {
    format!("Question {at} of {total}")
}

#[must_use]
pub fn bring(title: &str) -> String {
    format!("Answer this first: {title}")
}

#[must_use]
pub const fn kind(approval: bool) -> &'static str {
    if approval { "Approval" } else { "Question" }
}

#[must_use]
pub fn announce_approval(title: &str) -> String {
    format!("Approval needed: {title}")
}

#[must_use]
pub fn announce_question(question: &str) -> String {
    format!("The assistant asks: {question}")
}
