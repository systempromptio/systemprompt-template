//! Every word the transcript shows, so the view bodies hold none.

use systemprompt_screens::store::MessageErrorKind;

mod counts;

pub(crate) use counts::thousands_of_tokens;
pub use counts::tokens;

pub(crate) const TRANSCRIPT: &str = "Conversation";
pub(crate) const LOADING: &str = "Loading the conversation";
pub(crate) const YOU: &str = "You";
pub(crate) const ASSISTANT: &str = "Assistant";
pub(crate) const COPY: &str = "Copy";
pub(crate) const COPIED: &str = "Copied";
pub(crate) const SHOW_MORE: &str = "Show more";
pub(crate) const SHOW_LESS: &str = "Show less";
pub(crate) const MESSAGE_ACTIONS: &str = "Message actions";
pub(crate) const REASONING: &str = "Reasoning";
pub(crate) const REASONING_LIVE: &str = "Reasoning now";
pub(crate) const WORKING: &str = "Working";
pub(crate) const SHOW: &str = "Show details";
pub(crate) const HIDE: &str = "Hide details";
pub(crate) const INPUT: &str = "Input";
pub(crate) const OUTPUT: &str = "Output";
pub(crate) const CHANGES: &str = "Changes";
pub(crate) const NEW_BELOW: &str = "New messages below";
pub(crate) const JUMP_TO_END: &str = "Jump to the latest message";
pub(crate) const LOAD_EARLIER: &str = "Load earlier messages";
pub(crate) const RETRY: &str = "Retry";
pub(crate) const RETRY_LOAD: &str = "Try again";
pub(crate) const APPROVAL: &str = "Approval request";
pub(crate) const COMPACTED: &str = "Earlier turns were summarised to save space";
pub(crate) const UNAVAILABLE: &str = "Conversation unavailable";
pub(crate) const OFFLINE_TITLE: &str = "Offline";
pub(crate) const OFFLINE: &str = "New messages arrive when the connection returns.";
pub(crate) const FACT_RULE: &str = "Held by";
pub(crate) const FACT_GRANT: &str = "Approve allows";
pub(crate) const GRANT_ONCE: &str = "This call, once";
pub(crate) const FACT_LAPSES: &str = "Lapses";
pub(crate) const FACT_DECIDED: &str = "Decided";
pub(crate) const TIMED_OUT: &str = "Timed out before anyone answered; the call did not run";
pub(crate) const WAITING_DECISION: &str = "Waiting for your decision";
pub(crate) const GO_TO_REQUEST: &str = "Go to the request in the composer's place";
pub(crate) const NOT_FOUND: &str = "The instance no longer holds this request";
pub(crate) const POLICY_TITLE: &str = "Blocked by policy";

pub(crate) const RUNNING: &str = "Running";
pub(crate) const WAITING: &str = "Waiting";
pub(crate) const DONE: &str = "Done";
pub(crate) const FAILED_TOOL: &str = "Tool failed";
pub(crate) const RULE_TITLE: &str = "Blocked by a rule";
pub(crate) const DENIED_BY_YOU: &str = "You denied this";
pub(crate) const STOPPED: &str = "Stopped";

// Why: a cause and the next step, joined the one way every message here is.
#[must_use]
pub fn explain(cause: impl AsRef<str>, next_step: &str) -> String {
    let cause = cause.as_ref().trim().trim_end_matches('.');
    if cause.is_empty() {
        return next_step.to_owned();
    }
    format!("{cause}. {next_step}")
}

pub(crate) const NEXT_POLICY: &str =
    "Ask an administrator to change the policy, or try another way.";
pub(crate) const NEXT_RULE: &str = "Change the rule in Settings, Permissions, or try another way.";
pub(crate) const NEXT_REJECTED: &str = "Say what to do instead in your next message.";
pub(crate) const NEXT_TOOL: &str = "The assistant sees this and can try again.";
pub(crate) const NEXT_LOAD: &str = "Check the connection, then try again.";
pub(crate) const NEXT_APPROVAL: &str = "Approve or deny it again.";
pub(crate) const NEXT_STREAM: &str = "What arrived is kept. Try again to follow it.";
pub(crate) const NEXT_REFUSED: &str =
    "Ask an administrator for access, or open another conversation.";
pub(crate) const PAUSED: &str =
    "Paused while the app is in the background. It catches up when you return.";
pub(crate) const REFUSED_OPEN: &str = "The instance refused to open this conversation";

#[must_use]
pub(crate) fn reconnecting(attempt: u32) -> String {
    if attempt <= 1 {
        "Connection dropped. Reconnecting".to_owned()
    } else {
        format!("Connection dropped. Reconnecting, attempt {attempt}")
    }
}

#[must_use]
pub(crate) fn sent_at(ago: &str, at: &str) -> String {
    format!("Sent {ago}, {at}")
}

#[must_use]
pub(crate) fn held_by(rule: &str) -> String {
    format!("Rule: {rule}")
}

#[must_use]
pub(crate) fn asked_by(agent: &str) -> String {
    format!("from {agent}")
}

#[must_use]
pub(crate) fn lapses(ms: i64) -> String {
    let minutes = (ms.max(0) + 59_999) / 60_000;
    match minutes {
        0 => "Now".to_owned(),
        1..=59 => format!("In {minutes} min"),
        _ => format!("In {} h {} min", minutes / 60, minutes % 60),
    }
}

#[must_use]
pub(crate) const fn decision(decision: super::ApprovalDecision) -> &'static str {
    match decision {
        super::ApprovalDecision::Allowed => "Approved once",
        super::ApprovalDecision::AllowedForSession => "Approved for this session",
        super::ApprovalDecision::AllowedAlways => "Always allowed",
        super::ApprovalDecision::Denied => "Denied",
    }
}

#[must_use]
pub(crate) fn denied_because(reason: &str) -> String {
    format!("Denied: {reason}")
}

#[must_use]
pub(crate) fn decided(d: super::ApprovalDecision) -> String {
    format!("{} by you", decision(d))
}

#[must_use]
pub(crate) fn decided_elsewhere(d: super::ApprovalDecision, by: Option<&str>) -> String {
    by.map_or_else(
        || format!("{} on another device", decision(d)),
        |who| format!("{} by {who} on another device", decision(d)),
    )
}

#[must_use]
pub(crate) const fn message_error(kind: MessageErrorKind) -> (&'static str, &'static str) {
    match kind {
        MessageErrorKind::Aborted => ("Reply stopped", "Send a message to continue."),
        MessageErrorKind::Auth => ("Sign-in expired", "Sign in again, then retry."),
        MessageErrorKind::OutputLength => ("Reply cut short", "Ask the assistant to continue."),
        MessageErrorKind::ContextOverflow => (
            "Conversation too long",
            "Start a new session, or compact this one.",
        ),
        MessageErrorKind::ContentFilter => {
            ("Reply withheld by the provider", "Rephrase the request.")
        },
        MessageErrorKind::Governance => (POLICY_TITLE, NEXT_POLICY),
        MessageErrorKind::Api => ("Provider unavailable", "Retry in a moment."),
        MessageErrorKind::Unknown => ("Reply interrupted", "Retry the last message."),
    }
}

#[must_use]
pub(crate) fn day(days_ago: i64) -> String {
    match days_ago {
        i64::MIN..=0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        2..=6 => format!("{days_ago} days ago"),
        7..=13 => "Last week".to_owned(),
        _ => format!("{} weeks ago", days_ago / 7),
    }
}

#[must_use]
pub(crate) fn ago(ms: i64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        i64::MIN..=0 => "just now".to_owned(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        _ => format!("{} d ago", minutes / 1440),
    }
}

#[must_use]
pub(crate) fn duration(ms: i64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.1} s", ms as f64 / 1000.0)
    }
}

#[must_use]
pub(crate) fn exit_code(code: i64) -> String {
    format!("Exit {code}")
}

// Why: what answering yes will do, in one sentence, from the permission
// core asks for; the exact subject follows it in mono.
#[must_use]
pub(crate) fn will_happen(permission: &str, many: bool) -> String {
    let what = match (permission, many) {
        ("read", false) => "read this file",
        ("read", true) => "read these files",
        ("edit" | "write", false) => "change this file",
        ("edit" | "write", true) => "change these files",
        ("bash" | "shell", _) => "run this command",
        ("webfetch", _) => "fetch this address",
        ("external_directory", _) => "work outside the project, in this folder",
        _ => return format!("The assistant will use {permission} on what is shown below."),
    };
    format!("The assistant will {what}.")
}

#[must_use]
pub(crate) fn toggle(what: &str, open: bool) -> String {
    format!("{}: {what}", if open { HIDE } else { SHOW })
}

#[must_use]
pub(crate) fn unseen(n: usize) -> String {
    if n <= 1 {
        NEW_BELOW.to_owned()
    } else {
        format!("{n} new messages below")
    }
}

#[must_use]
pub(crate) fn earlier(n: usize) -> String {
    format!("{LOAD_EARLIER} ({n} more)")
}
