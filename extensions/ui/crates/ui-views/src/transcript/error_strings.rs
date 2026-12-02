//! What a reply's error and a failed send say to the person: a title and
//! one sentence by the error's kind, never the machine text, which the
//! reply's notice keeps behind a collapsed Details disclosure. A governance
//! failure is read from the code the gateway puts in its detail
//! (`authz denied [<policy>]: <reason>`): the authz hook's fault means
//! governance could not be reached, which is retryable and not the
//! person's doing; any other policy is a rule that refused the request,
//! and it is named.

use systemprompt_screens::store::{MessageError, MessageErrorKind};

use super::strings::POLICY_TITLE;

pub const DETAILS: &str = "Details";
pub const HIDE_DETAILS: &str = "Hide details";
pub const UNREACHABLE_TITLE: &str = "Governance unreachable";
pub const NEXT_UNREACHABLE: &str =
    "The policy service did not answer, so nothing was sent. This is not something you did: try again in a moment.";
pub const NEXT_REFUSED: &str =
    "A governance rule refused this request. Ask an administrator to change the policy, or try another way.";
pub const NOT_SENT: &str = "Message not sent";
pub const NEXT_SEND: &str = "Your message is kept here. Send it again when ready.";

// Why: the marker the gateway and the MCP host write before the policy's
// code, and the code the authz hook's own fault is audited under.
const DENIED_MARK: &str = "authz denied [";
const HOOK_FAULT: &str = "authz_hook_fault";

/// Why governance stopped a request, as the person needs to know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceCause {
    /// The policy service could not be asked; retrying may work.
    Unreachable,
    /// A rule refused it, named when the detail carries its code.
    Refused(Option<String>),
}

// Why: the policy code between the denial marker and its closing bracket.
fn policy_code(detail: &str) -> Option<&str> {
    let start = detail.find(DENIED_MARK)? + DENIED_MARK.len();
    let rest = &detail[start..];
    let end = rest.find(']')?;
    Some(rest[..end].trim()).filter(|code| !code.is_empty())
}

/// Reads a governance detail: the hook's fault is `Unreachable`, any other
/// code a refusal by that rule, no code a refusal by an unnamed rule.
#[must_use]
pub fn governance_cause(detail: &str) -> GovernanceCause {
    match policy_code(detail) {
        Some(HOOK_FAULT) => GovernanceCause::Unreachable,
        Some(code) => GovernanceCause::Refused(Some(code.to_owned())),
        None => GovernanceCause::Refused(None),
    }
}

/// A reply error's reading: its title, one sentence, and whether a retry
/// is offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReading {
    pub title: &'static str,
    pub sentence: String,
    pub retryable: bool,
}

#[must_use]
pub fn reading(error: &MessageError) -> ErrorReading {
    if error.kind == MessageErrorKind::Governance {
        return match governance_cause(&error.message) {
            GovernanceCause::Unreachable => ErrorReading {
                title: UNREACHABLE_TITLE,
                sentence: NEXT_UNREACHABLE.to_owned(),
                retryable: true,
            },
            GovernanceCause::Refused(rule) => ErrorReading {
                title: POLICY_TITLE,
                sentence: refused(rule.as_deref()),
                retryable: error.retryable,
            },
        };
    }
    let (title, next) = super::strings::message_error(error.kind);
    ErrorReading {
        title,
        sentence: next.to_owned(),
        retryable: error.retryable,
    }
}

#[must_use]
pub fn refused(rule: Option<&str>) -> String {
    match rule {
        Some(rule) => format!(
            "The rule {rule} refused this request. Ask an administrator to change the policy, or try another way."
        ),
        None => NEXT_REFUSED.to_owned(),
    }
}

/// The line over the composer after a failed send: what happened in a few
/// words and that the draft is kept; the machine detail is never repeated
/// here (the reply's notice holds it).
#[must_use]
pub fn not_sent(cause: &str) -> String {
    let head = if cause.contains(DENIED_MARK) {
        match governance_cause(cause) {
            GovernanceCause::Unreachable => UNREACHABLE_TITLE,
            GovernanceCause::Refused(_) => POLICY_TITLE,
        }
    } else {
        NOT_SENT
    };
    format!("{head}. {NEXT_SEND}")
}
