//! What a reply's error and a failed send say to the person: a title and
//! one sentence by the error's kind, never the machine text, which the
//! reply's notice keeps behind a collapsed Details disclosure. A governance
//! failure is read from the code the gateway puts in its detail
//! (`authz denied [<policy>]: <reason>`): the authz hook's fault means
//! governance could not be reached, which is retryable and not the
//! person's doing; any other policy is a rule that refused the request,
//! and it is named.

use systemprompt_models::session::{MessageError, MessageErrorKind};

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::errors::{ErrorWords as E, message_error};

// Why: the marker the gateway and the MCP host write before the policy's
// code, and the code the authz hook's own fault is audited under.
const DENIED_MARK: &str = "authz denied [";
const HOOK_FAULT: &str = "authz_hook_fault";

/// Why governance stopped a request, as the person needs to know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceCause {
    Unreachable,
    Refused(Option<String>),
}

// Why: the policy code between the denial marker and its closing bracket.
fn policy_code(detail: &str) -> Option<&str> {
    let start = detail.find(DENIED_MARK)? + DENIED_MARK.len();
    let rest = &detail[start..];
    let end = rest.find(']')?;
    Some(rest[..end].trim()).filter(|code| !code.is_empty())
}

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
pub fn reading(locale: Locale, error: &MessageError) -> ErrorReading {
    if error.kind == MessageErrorKind::Governance {
        return match governance_cause(&error.message) {
            GovernanceCause::Unreachable => ErrorReading {
                title: E::UnreachableTitle.text(locale),
                sentence: E::NextUnreachable.text(locale).to_owned(),
                retryable: true,
            },
            GovernanceCause::Refused(rule) => ErrorReading {
                title: E::PolicyTitle.text(locale),
                sentence: refused(locale, rule.as_deref()),
                retryable: error.retryable,
            },
        };
    }
    let (title, next) = message_error(error.kind);
    ErrorReading {
        title: title.text(locale),
        sentence: next.text(locale).to_owned(),
        retryable: error.retryable,
    }
}

#[must_use]
pub(crate) fn refused(locale: Locale, rule: Option<&str>) -> String {
    rule.map_or_else(
        || E::NextGovernanceRefused.text(locale).to_owned(),
        |rule| E::RuleRefused.say(locale, &[("rule", rule)]),
    )
}

#[must_use]
pub fn not_sent(cause: &str, locale: Locale) -> String {
    let head = if cause.contains(DENIED_MARK) {
        match governance_cause(cause) {
            GovernanceCause::Unreachable => E::UnreachableTitle,
            GovernanceCause::Refused(_) => E::PolicyTitle,
        }
    } else {
        E::NotSent
    };
    format!("{}. {}", head.text(locale), E::NextSend.text(locale))
}

// Why: the gateway's secret-scan refusal names the kind of secret and where
// it was found; the person reads it as one sentence, and the fingerprint
// stays in the call's own output behind its disclosure.
const SECRET_MARK: &str = "secret detected:";

#[must_use]
pub(crate) fn policy_reason(locale: Locale, why: &str) -> String {
    let plain = why.trim_start_matches("[GOVERNANCE]").trim();
    if let Some(at) = plain.find(SECRET_MARK) {
        let found = plain[at + SECRET_MARK.len()..].trim();
        let (kind, rest) = found.split_once(" at ").unwrap_or((found, ""));
        let place = rest
            .split_whitespace()
            .next()
            .and_then(|path| path.rsplit('.').next())
            .unwrap_or("");
        // Why: an acronym (AWS) keeps its capitals; the rest reads in lower case.
        let kind = kind
            .split_whitespace()
            .map(|w| {
                if w.chars().all(|c| c.is_ascii_uppercase()) {
                    w.to_owned()
                } else {
                    w.to_lowercase()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        // Why: English names the kind with its article; the other tables
        // write it after a colon, where none is needed.
        let what = match locale {
            Locale::En if kind.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) => {
                format!("an {kind}")
            },
            Locale::En => format!("a {kind}"),
            Locale::Es | Locale::Fr | Locale::Nl => kind,
        };
        return if place.is_empty() {
            E::SecretFound.say(locale, &[("what", &what)])
        } else {
            E::SecretFoundIn.say(locale, &[("what", &what), ("place", place)])
        };
    }
    plain.split(" (").next().unwrap_or(plain).trim().to_owned()
}
