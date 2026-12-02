//! The approvals page's words.

use crate::transcript::ApprovalDecision;

use super::RecentOutcome;

pub(crate) const APPROVALS: &str = "Approvals";
pub(crate) const LIST: &str = "Approval requests and recent decisions";
pub(crate) const WAITING: &str = "Waiting for you";
pub(crate) const RECENT: &str = "Recent decisions";
pub(crate) const EMPTY: &str = "Nothing is waiting for you and nothing was decided recently.";
pub(crate) const UNAVAILABLE: &str = "Approvals unavailable";
pub(crate) const RETRY: &str = "Retry";

#[must_use]
pub(crate) fn lapses(ms: i64) -> String {
    let minutes = (ms.max(0) + 59_999) / 60_000;
    match minutes {
        0 => "Lapses now".to_owned(),
        1..=59 => format!("Lapses in {minutes} min"),
        _ => format!("Lapses in {} h {} min", minutes / 60, minutes % 60),
    }
}

const fn decision(decision: ApprovalDecision) -> &'static str {
    match decision {
        ApprovalDecision::Allowed => "Approved once",
        ApprovalDecision::AllowedForSession => "Approved for the session",
        ApprovalDecision::AllowedAlways => "Always allowed",
        ApprovalDecision::Denied => "Denied",
    }
}

#[must_use]
pub(crate) fn outcome(outcome: RecentOutcome) -> String {
    match outcome {
        RecentOutcome::Decided(d) => format!("{} by you", decision(d)),
        RecentOutcome::DecidedElsewhere(d) => format!("{} on another device", decision(d)),
        RecentOutcome::TimedOut => "Timed out".to_owned(),
    }
}

#[must_use]
pub(crate) fn waiting_label(tool: &str, agent: &str) -> String {
    format!("{tool}, asked by {agent}")
}
