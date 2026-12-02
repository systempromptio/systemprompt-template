//! What a reply's error says in English.

use super::ErrorWords;

#[must_use]
pub(super) const fn text(key: ErrorWords) -> &'static str {
    match key {
        ErrorWords::Details => "Details",
        ErrorWords::HideDetails => "Hide details",
        ErrorWords::PolicyTitle => "Blocked by policy",
        ErrorWords::NextPolicy => "Ask an administrator to change the policy, or try another way.",
        ErrorWords::UnreachableTitle => "Governance unreachable",
        ErrorWords::NextUnreachable => {
            "The policy service did not answer, so nothing was sent. This is not something you did: try again in a moment."
        },
        ErrorWords::NextGovernanceRefused => {
            "A governance rule refused this request. Ask an administrator to change the policy, or try another way."
        },
        ErrorWords::RuleRefused => {
            "The rule {{rule}} refused this request. Ask an administrator to change the policy, or try another way."
        },
        ErrorWords::NotSent => "Message not sent",
        ErrorWords::NextSend => "Your message is kept here. Send it again when ready.",
        ErrorWords::SecretFound => "Secret scan found {{what}}.",
        ErrorWords::SecretFoundIn => "Secret scan found {{what}} in the {{place}}.",
        ErrorWords::AbortedTitle => "Reply stopped",
        ErrorWords::AbortedNext => "Send a message to continue.",
        ErrorWords::AuthTitle => "Sign-in expired",
        ErrorWords::AuthNext => "Sign in again, then retry.",
        ErrorWords::LengthTitle => "Reply cut short",
        ErrorWords::LengthNext => "Ask the assistant to continue.",
        ErrorWords::OverflowTitle => "Conversation too long",
        ErrorWords::OverflowNext => "Start a new session, or compact this one.",
        ErrorWords::FilterTitle => "Reply withheld by the provider",
        ErrorWords::FilterNext => "Rephrase the request.",
        ErrorWords::ApiTitle => "Provider unavailable",
        ErrorWords::ApiNext => "Retry in a moment.",
        ErrorWords::UnknownTitle => "Reply interrupted",
        ErrorWords::UnknownNext => "Retry the last message.",
    }
}
