//! Every word the transcript shows, so the view bodies hold none.

use systemprompt_engine::store::MessageErrorKind;

pub const TRANSCRIPT: &str = "Conversation";
pub const LOADING: &str = "Loading the conversation";
pub const YOU: &str = "You";
pub const ASSISTANT: &str = "Assistant";
pub const REASONING: &str = "Reasoning";
pub const REASONING_LIVE: &str = "Reasoning now";
pub const SHOW: &str = "Show details";
pub const HIDE: &str = "Hide details";
pub const INPUT: &str = "Input";
pub const OUTPUT: &str = "Output";
pub const CHANGES: &str = "Changes";
pub const NEW_BELOW: &str = "New messages below";
pub const JUMP_TO_END: &str = "Jump to the latest message";
pub const LOAD_EARLIER: &str = "Load earlier messages";
pub const RETRY: &str = "Retry";
pub const RETRY_LOAD: &str = "Try again";
pub const APPROVAL: &str = "Approval request";
pub const APPROVE: &str = "Approve";
pub const DENY: &str = "Deny";
pub const APPROVING: &str = "Approving";
pub const DENYING: &str = "Denying";
pub const COMPACTED: &str = "Earlier turns were summarised to save space";
pub const UNAVAILABLE: &str = "Conversation unavailable";
pub const OFFLINE_TITLE: &str = "Offline";
pub const OFFLINE: &str =
    "You are offline. This is what was saved; new messages arrive when the connection returns.";
pub const POLICY_TITLE: &str = "Blocked by policy";

pub const RUNNING: &str = "Running";
pub const WAITING: &str = "Waiting";
pub const DONE: &str = "Done";
pub const FAILED_TOOL: &str = "Tool failed";
pub const RULE_TITLE: &str = "Blocked by a rule";
pub const DENIED_BY_YOU: &str = "You denied this";
pub const STOPPED: &str = "Stopped";

// Why: a cause and the next step, joined the one way every message here is.
#[must_use]
pub fn explain(cause: impl AsRef<str>, next_step: &str) -> String {
    let cause = cause.as_ref().trim().trim_end_matches('.');
    if cause.is_empty() {
        return next_step.to_owned();
    }
    format!("{cause}. {next_step}")
}

pub const NEXT_POLICY: &str = "Ask an administrator to change the policy, or try another way.";
pub const NEXT_RULE: &str = "Change the rule in Settings, Permissions, or try another way.";
pub const NEXT_REJECTED: &str = "Say what to do instead in your next message.";
pub const NEXT_TOOL: &str = "The assistant sees this and can try again.";
pub const NEXT_LOAD: &str = "Check the connection, then try again.";
pub const NEXT_APPROVAL: &str = "Approve or deny it again.";

#[must_use]
pub const fn message_error(kind: MessageErrorKind) -> (&'static str, &'static str) {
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
pub fn day(days_ago: i64) -> String {
    match days_ago {
        i64::MIN..=0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        2..=6 => format!("{days_ago} days ago"),
        7..=13 => "Last week".to_owned(),
        _ => format!("{} weeks ago", days_ago / 7),
    }
}

#[must_use]
pub fn ago(ms: i64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        i64::MIN..=0 => "just now".to_owned(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        _ => format!("{} d ago", minutes / 1440),
    }
}

#[must_use]
pub fn tokens(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n == 1 {
        format!("{out} token")
    } else {
        format!("{out} tokens")
    }
}

#[must_use]
pub fn duration(ms: i64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.1} s", ms as f64 / 1000.0)
    }
}

#[must_use]
pub fn exit_code(code: i64) -> String {
    format!("Exit {code}")
}

// Why: what answering yes will do, in one sentence, from the permission
// core asks for; the exact subject follows it in mono.
#[must_use]
pub fn will_happen(permission: &str, many: bool) -> String {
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
pub fn approve_named(title: &str) -> String {
    format!("{APPROVE}: {title}")
}

#[must_use]
pub fn deny_named(title: &str) -> String {
    format!("{DENY}: {title}")
}

#[must_use]
pub fn toggle(what: &str, open: bool) -> String {
    format!("{}: {what}", if open { HIDE } else { SHOW })
}

#[must_use]
pub fn unseen(n: usize) -> String {
    if n <= 1 {
        NEW_BELOW.to_owned()
    } else {
        format!("{n} new messages below")
    }
}

#[must_use]
pub fn earlier(n: usize) -> String {
    format!("{LOAD_EARLIER} ({n} more)")
}
