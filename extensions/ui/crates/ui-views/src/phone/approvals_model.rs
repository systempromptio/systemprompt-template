//! The Approvals destination's reading of the library's queue: where the
//! read stands, the words of a fault, how a decided request ended, and the
//! page's model of waiting requests and recent decisions.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{
    ApprovalOutcome, ApprovalView, ApprovalsSnapshot, DecidedApproval, FeatureFault, FeaturePhase,
    Recording,
};
use systemprompt_screens::governance::ago;

use crate::approvals::{ApprovalsModel, RecentApproval, RecentOutcome, WaitingApproval};
use crate::governance::PageLoad;
use crate::transcript::{ApprovalDecision, ApprovalOutcome as RecordOutcome, RowRef};

const UNKNOWN_TOOL: &str = "A held call";

pub(super) fn utc(at: SystemTime) -> DateTime<Utc> {
    DateTime::<Utc>::from(at)
}

/// Where the page's read stands, in the shared page's terms.
#[must_use]
pub(super) fn load(phase: &FeaturePhase, now: SystemTime) -> PageLoad {
    match phase {
        FeaturePhase::Loading => PageLoad::Loading,
        FeaturePhase::Empty => PageLoad::Empty,
        FeaturePhase::Content | FeaturePhase::Waiting => PageLoad::Ready,
        FeaturePhase::Stale { since, fault } => PageLoad::Stale {
            since: ago(utc(*since), utc(now)),
            cause: cause(fault).to_owned(),
        },
        FeaturePhase::Error { fault } => PageLoad::Failed {
            cause: cause(fault).to_owned(),
        },
    }
}

// Why: a refusal by policy is drawn as a failure with its words, since the
// page's refusal needs the rule and source the library does not report.
#[must_use]
pub(super) const fn cause(fault: &FeatureFault) -> &'static str {
    match fault {
        FeatureFault::CredentialRefused => {
            "The instance no longer accepts this sign-in. Sign in again."
        },
        FeatureFault::Forbidden { .. } => "This account may not read approvals.",
        FeatureFault::PolicyDenied => "A policy of the instance refuses approvals.",
        FeatureFault::NotFound { .. } => "The instance does not hold this request.",
        FeatureFault::Limit { .. } => "The instance is limiting requests. Try again shortly.",
        FeatureFault::BelowMinimumVersion => {
            "This app is older than the instance accepts. Update it."
        },
        FeatureFault::Network { .. } => "The instance could not be reached.",
        FeatureFault::Protocol { .. } => "The instance answered in a way this app cannot read.",
    }
}

const fn decision(outcome: &ApprovalOutcome) -> Option<ApprovalDecision> {
    match outcome {
        ApprovalOutcome::Allowed => Some(ApprovalDecision::Allowed),
        ApprovalOutcome::AllowedForSession => Some(ApprovalDecision::AllowedForSession),
        ApprovalOutcome::Denied { .. } => Some(ApprovalDecision::Denied),
        ApprovalOutcome::TimedOut => None,
    }
}

const fn recent_outcome(decided: &DecidedApproval) -> RecentOutcome {
    match (decided.recording, decision(&decided.outcome)) {
        (Recording::Recorded, Some(d)) => RecentOutcome::Decided(d),
        (Recording::DecidedElsewhere, Some(d)) => RecentOutcome::DecidedElsewhere(d),
        _ => RecentOutcome::TimedOut,
    }
}

// Why: the decider's display name does not reach the phone (only a user
// id does), so an outcome from elsewhere names no one.
pub(super) const fn settled(decided: &DecidedApproval) -> RecordOutcome {
    match recent_outcome(decided) {
        RecentOutcome::Decided(d) => RecordOutcome::Decided(d),
        RecentOutcome::DecidedElsewhere(decision) => {
            RecordOutcome::DecidedElsewhere { decision, by: None }
        },
        RecentOutcome::TimedOut => RecordOutcome::TimedOut,
    }
}

pub(super) fn subject(view: Option<&ApprovalView>) -> (String, String) {
    view.map_or_else(
        || (UNKNOWN_TOOL.to_owned(), String::new()),
        |v| (v.tool.clone(), v.summary.clone()),
    )
}

/// The page's model for `snapshot` at `now`.
#[must_use]
pub(super) fn model(snapshot: &ApprovalsSnapshot, now: SystemTime) -> ApprovalsModel {
    let at = utc(now);
    let waiting = snapshot
        .pending
        .iter()
        .map(|v| WaitingApproval {
            call: RowRef(v.call_id.as_str().to_owned()),
            tool: v.tool.clone(),
            summary: v.summary.clone(),
            agent: v.agent.as_str().to_owned(),
            lapses_in_ms: (v.expires_at - at).num_milliseconds(),
        })
        .collect();
    let recent = snapshot
        .decided
        .iter()
        .map(|d| {
            let (tool, summary) = subject(d.view.as_ref());
            RecentApproval {
                call: RowRef(d.call_id.as_str().to_owned()),
                tool,
                summary,
                outcome: recent_outcome(d),
                ago: ago(d.decided_at, at),
            }
        })
        .collect();
    ApprovalsModel {
        load: load(&snapshot.phase, now),
        waiting,
        recent,
    }
}
