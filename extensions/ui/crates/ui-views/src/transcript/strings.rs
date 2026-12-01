//! Every word the transcript shows, so the view bodies hold none.

use systemprompt_screens::store::MessageErrorKind;

pub const TRANSCRIPT: &str = "Conversation";
pub const LOADING: &str = "Loading the conversation";
pub const YOU: &str = "You";
pub const ASSISTANT: &str = "Assistant";
pub const COPY: &str = "Copy";
pub const COPIED: &str = "Copied";
pub const MESSAGE_ACTIONS: &str = "Message actions";
pub const REASONING: &str = "Reasoning";
pub const REASONING_LIVE: &str = "Reasoning now";
pub const WORKING: &str = "Working";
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
pub const OFFLINE: &str = "New messages arrive when the connection returns.";
pub const QUEUE_NEXT: &str = "They send in order when the connection returns.";
pub const FACT_RULE: &str = "Held by";
pub const FACT_GRANT: &str = "Approve allows";
pub const GRANT_ONCE: &str = "This call, once";
pub const FACT_LAPSES: &str = "Lapses";
pub const FACT_DECIDED: &str = "Decided";
pub const QUEUED_DECISION: &str = "Queued, not sent: it sends when the connection returns. If the request lapses first, the call does not run.";
pub const DECISIONS_ON_CARDS: &str = "Decisions wait on their own cards.";
pub const ALWAYS: &str = "Always allow…";
pub const ALWAYS_NAMED: &str = "Always allow requests like this";
pub const ALWAYS_TITLE: &str = "Always allow";
pub const ALWAYS_CONFIRM: &str = "Always allow";
pub const CANCEL: &str = "Cancel";
pub const TIMED_OUT: &str = "Timed out before anyone answered; the call did not run";
pub const NOT_FOUND: &str = "The instance no longer holds this request";
pub const FEEDBACK: &str = "Reason for denying";
pub const FEEDBACK_HINT: &str = "Optional. The agent is told why.";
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
pub const NEXT_STREAM: &str = "What arrived is kept. Try again to follow it.";
pub const NEXT_REFUSED: &str = "Ask an administrator for access, or open another conversation.";
pub const PAUSED: &str =
    "Paused while the app is in the background. It catches up when you return.";
pub const REFUSED_OPEN: &str = "The instance refused to open this conversation";

#[must_use]
pub fn reconnecting(attempt: u32) -> String {
    if attempt <= 1 {
        "Connection dropped. Reconnecting".to_owned()
    } else {
        format!("Connection dropped. Reconnecting, attempt {attempt}")
    }
}

#[must_use]
pub fn sent_at(ago: &str, at: &str) -> String {
    format!("Sent {ago}, {at}")
}

#[must_use]
pub fn held_by(rule: &str) -> String {
    format!("Rule: {rule}")
}

#[must_use]
pub fn asked_by(agent: &str) -> String {
    format!("from {agent}")
}

#[must_use]
pub fn lapses(ms: i64) -> String {
    let minutes = (ms.max(0) + 59_999) / 60_000;
    match minutes {
        0 => "Now".to_owned(),
        1..=59 => format!("In {minutes} min"),
        _ => format!("In {} h {} min", minutes / 60, minutes % 60),
    }
}

#[must_use]
pub fn widens(permission: &str) -> String {
    format!("Allow every {permission} request under this root from now on, without asking?")
}

#[must_use]
pub fn always_named(root: &str) -> String {
    format!("Always allow under {root}")
}

#[must_use]
pub const fn decision(decision: super::ApprovalDecision) -> &'static str {
    match decision {
        super::ApprovalDecision::Allowed => "Approved once",
        super::ApprovalDecision::AllowedForSession => "Approved for this session",
        super::ApprovalDecision::AllowedAlways => "Always allowed",
        super::ApprovalDecision::Denied => "Denied",
    }
}

#[must_use]
pub fn decided(d: super::ApprovalDecision) -> String {
    format!("{} by you", decision(d))
}

#[must_use]
pub fn decided_elsewhere(d: super::ApprovalDecision, by: Option<&str>) -> String {
    match by {
        Some(who) => format!("{} by {who} on another device", decision(d)),
        None => format!("{} on another device", decision(d)),
    }
}

#[must_use]
pub fn saved(ago_words: &str) -> String {
    format!("Showing what was saved {ago_words}")
}

#[must_use]
pub fn queued(n: usize) -> String {
    if n == 1 {
        "1 action waits to send".to_owned()
    } else {
        format!("{n} actions wait to send")
    }
}

#[must_use]
pub const fn action(kind: systemprompt_screens::optimistic::ActionKind) -> &'static str {
    use systemprompt_screens::optimistic::ActionKind as A;
    match kind {
        A::Approve => "Approve",
        A::Deny => "Deny",
        A::Widen => "Always allow",
        A::Steer => "Steer the reply",
        A::Cancel => "Stop the reply",
        A::Send => "Send a message",
        A::MarkRead => "Mark as read",
        A::ModeSwitch => "Switch mode",
    }
}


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
pub fn thousands_of_tokens(n: u64) -> String {
    format!("{}k tokens", n / 1_000)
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
