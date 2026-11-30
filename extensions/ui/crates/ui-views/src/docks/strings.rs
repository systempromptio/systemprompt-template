//! Every word the docks show, so the view bodies hold none.

pub const DOCK: &str = "Waiting for you";
pub const QUESTION: &str = "Question from the assistant";
pub const ALWAYS_ASK: &str = "Always allow";
pub const ALWAYS_CONFIRM: &str = "Always allow these";
pub const KEEP_ASKING: &str = "Keep asking";
pub const APPROVE: &str = "Approve";
pub const DENY: &str = "Deny";
pub const ANSWER: &str = "Answer";
pub const NEXT_QUESTION: &str = "Next question";
pub const SKIP: &str = "Skip";
pub const SENDING: &str = "Sending your answer";
pub const SKIPPING: &str = "Skipping the question";
pub const OWN_ANSWER: &str = "Your own answer";
pub const OWN_PLACEHOLDER: &str = "Or type your own answer";
pub const OPTIONS: &str = "Options";
pub const PICK: &str = "to pick";
pub const WAITING: &str = "Waiting requests";
pub const OFFLINE_TITLE: &str = "Offline";
pub const OFFLINE: &str =
    "You are offline. Your answer is kept and sent when the connection returns.";
pub const NEXT_ANSWER: &str = "Answer again, or skip the question.";
pub const GRABBER: &str = "Request sheet";

#[must_use]
pub fn rule(permission: &str) -> String {
    format!("Your {permission} rule asks before this runs")
}

#[must_use]
pub fn waiting(n: usize) -> String {
    if n == 1 {
        "1 more waiting".to_owned()
    } else {
        format!("{n} more waiting")
    }
}

// Why: widening names its exact scope, so the second step says what the
// person is agreeing to rather than asking "are you sure".
#[must_use]
pub fn widen_scope(patterns: &[String]) -> String {
    format!(
        "Allow {} for the rest of this session? Later requests that match run without asking.",
        patterns.join(", ")
    )
}

#[must_use]
pub fn of(at: usize, total: usize) -> String {
    format!("Question {at} of {total}")
}

#[must_use]
pub fn then(title: &str) -> String {
    format!("Then: {title}")
}

#[must_use]
pub fn announce_approval(title: &str) -> String {
    format!("Approval needed: {title}")
}

#[must_use]
pub fn announce_question(question: &str) -> String {
    format!("The assistant asks: {question}")
}
