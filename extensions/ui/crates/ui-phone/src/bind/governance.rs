//! The client's governance snapshot as the answers the Governance section
//! hears: the decisions as rows, and a fault or an error as the problem the
//! page says.

use chrono::{DateTime, Utc};
use systemprompt_mobile::{FeatureFault, FeaturePhase, GovernanceSnapshot, MobileError};
use systemprompt_models::bridge::governance_decisions::{DecisionVerdict, GovernanceDecisionView};
use systemprompt_ui_sections::governance::{
    DecisionRow, GovernanceAnswer, GovernanceAsked, GovernanceCapability, GovernanceProblem,
    GovernanceRead, Outcome, RuleSource,
};
use systemprompt_ui_sections::row::RowRef;

const fn outcome(verdict: DecisionVerdict) -> Outcome {
    match verdict {
        DecisionVerdict::Allow => Outcome::Allowed,
        DecisionVerdict::Warn => Outcome::Warned,
        DecisionVerdict::Deny => Outcome::Denied,
        DecisionVerdict::Pending => Outcome::Pending,
    }
}

fn said(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

// Why: the instance's list names the tool and the policy that decided, not
// what the call acted on, so a row has no subject.
fn row(decision: &GovernanceDecisionView) -> DecisionRow {
    DecisionRow {
        id: RowRef(decision.id.clone()),
        tool: decision.tool_name.to_string(),
        subject: String::new(),
        outcome: outcome(decision.verdict),
        source: RuleSource::Instance,
        policy: said(&decision.policy),
        reason: said(&decision.reason),
        at: decision.decided_at,
        session: Some(RowRef(decision.session_id.to_string())),
        trace: decision.trace_id.as_ref().map(ToString::to_string),
    }
}

// Why: the phone reads the decisions; the rules are written and listed on
// the desktop.
fn read(snapshot: &GovernanceSnapshot, now: DateTime<Utc>) -> GovernanceRead {
    GovernanceRead {
        rules: Vec::new(),
        decisions: snapshot.decisions.iter().map(row).collect(),
        more: !snapshot.exhausted,
        at: snapshot.refreshed_at.unwrap_or(now),
    }
}

#[must_use]
pub const fn fault_problem(fault: &FeatureFault) -> GovernanceProblem {
    match fault {
        FeatureFault::CredentialRefused => GovernanceProblem::SignIn,
        FeatureFault::Forbidden { .. } => GovernanceProblem::Forbidden,
        FeatureFault::PolicyDenied => GovernanceProblem::Policy,
        FeatureFault::NotFound { .. } => GovernanceProblem::NotServed,
        FeatureFault::Limit { .. } => GovernanceProblem::Limit,
        FeatureFault::BelowMinimumVersion => GovernanceProblem::TooOld,
        FeatureFault::Network { .. } => GovernanceProblem::Unreachable,
        FeatureFault::Protocol { status } => GovernanceProblem::Unreadable(*status),
    }
}

#[must_use]
pub const fn error_problem(error: &MobileError) -> GovernanceProblem {
    match error {
        MobileError::NotSignedIn => GovernanceProblem::SignIn,
        MobileError::Forbidden => GovernanceProblem::Forbidden,
        MobileError::PolicyDenied => GovernanceProblem::Policy,
        MobileError::NotFound => GovernanceProblem::NotServed,
        MobileError::LimitRefused { .. } => GovernanceProblem::Limit,
        MobileError::VersionTooOld => GovernanceProblem::TooOld,
        MobileError::Network => GovernanceProblem::Unreachable,
        MobileError::Refused { status } => GovernanceProblem::Unreadable(Some(*status)),
        MobileError::Faulted { fault } => fault_problem(fault),
        MobileError::FeatureNotAdmitted { .. } => GovernanceProblem::Withheld {
            capability: GovernanceCapability::Decisions,
        },
        _ => GovernanceProblem::Unreadable(None),
    }
}

// Why: stale rows are the read and why the newer one failed, in that
// order; a list still loading says nothing yet.
#[must_use]
pub fn answers(snapshot: &GovernanceSnapshot, now: DateTime<Utc>) -> Vec<GovernanceAnswer> {
    let heard = || GovernanceAnswer::Read(Box::new(read(snapshot, now)));
    let refused = |fault: &FeatureFault| GovernanceAnswer::Refused {
        asked: GovernanceAsked::Read,
        problem: fault_problem(fault),
    };
    match &snapshot.phase {
        FeaturePhase::Loading => Vec::new(),
        FeaturePhase::Empty | FeaturePhase::Content | FeaturePhase::Waiting => vec![heard()],
        FeaturePhase::Stale { fault, .. } => vec![heard(), refused(fault)],
        FeaturePhase::Error { fault } => vec![refused(fault)],
    }
}
