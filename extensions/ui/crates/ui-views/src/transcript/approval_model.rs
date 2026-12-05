//! An approval request in its two lives: pending, held by the docks while
//! the person answers it, and settled, the record the transcript keeps once
//! an outcome is known. The two are different types, so the transcript's
//! list can never hold a request still asking.

use systemprompt_models::session::permission::PermissionRequest;
use systemprompt_ui_components::theme::rune::TextEdit;

/// How an answer was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    Allowed,
    AllowedForSession,
    AllowedAlways,
    Denied,
}

/// Where a pending request's answer stands.
///
/// `Widening` shows the rule an Always answer would add and waits for its
/// confirmation; `GivingReason` holds the deny-with-reason field open (its
/// draft is [`PendingApproval::reason`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ApprovalPhase {
    #[default]
    Asking,
    Approving,
    Denying {
        feedback: Option<String>,
    },
    Widening,
    ApprovingAlways,
    GivingReason,
    Refused {
        cause: String,
    },
    Queued(ApprovalDecision),
}

impl ApprovalPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(
            self,
            Self::Approving | Self::Denying { .. } | Self::ApprovingAlways | Self::Queued(_)
        )
    }

    // Why: the phases that take a first answer; a stage (widening, a
    // reason) is backed out of before another answer is given.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        matches!(self, Self::Asking | Self::Refused { .. })
    }

    // Why: the decision an answer in flight will record once the server
    // takes it.
    #[must_use]
    pub const fn sending(&self) -> Option<ApprovalDecision> {
        match self {
            Self::Approving => Some(ApprovalDecision::Allowed),
            Self::ApprovingAlways => Some(ApprovalDecision::AllowedAlways),
            Self::Denying { .. } => Some(ApprovalDecision::Denied),
            Self::Queued(decision) => Some(*decision),
            Self::Asking | Self::Widening | Self::GivingReason | Self::Refused { .. } => None,
        }
    }
}

/// How a settled request ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalOutcome {
    Decided(ApprovalDecision),
    DecidedElsewhere {
        decision: ApprovalDecision,
        by: Option<String>,
    },
    TimedOut,
    NotFound,
}

/// What the instance's approval view says about a request beyond the gate's
/// question: the agent that asked, the rule that held the call, and how long
/// until it lapses.
///
/// The host fills what core carries (the phone view's agent and expiry); a
/// missing fact is not drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalFacts {
    pub agent: Option<String>,
    pub rule: Option<String>,
    pub lapses_in_ms: Option<i64>,
    pub decided_at_ms: Option<i64>,
}

/// A request from core awaiting the person's answer, keyed by its tool
/// call. `reason` is the deny-with-reason draft, kept beside the phase as a
/// question keeps its own words.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub call: String,
    pub request: PermissionRequest,
    pub facts: ApprovalFacts,
    pub phase: ApprovalPhase,
    pub reason: TextEdit,
}

impl PendingApproval {
    #[must_use]
    pub fn new(call: impl Into<String>, request: PermissionRequest, facts: ApprovalFacts) -> Self {
        Self {
            call: call.into(),
            request,
            facts,
            phase: ApprovalPhase::Asking,
            reason: TextEdit::default(),
        }
    }

    // Why: the root an Always answer widens to, as core's request names it.
    #[must_use]
    pub fn root(&self) -> Option<String> {
        (!self.request.always.is_empty()).then(|| self.request.always.join("\n"))
    }

    // Why: the reason typed, or none when the field is blank.
    #[must_use]
    pub fn feedback(&self) -> Option<String> {
        let typed = self.reason.text.trim();
        (!typed.is_empty()).then(|| typed.to_owned())
    }

    // Why: a deny this window sent keeps the reason it carried; an outcome
    // decided anywhere else, or any other answer, has none of ours.
    #[must_use]
    pub fn settle(self, outcome: ApprovalOutcome) -> ApprovalRecord {
        let reason = match (&outcome, self.phase) {
            (
                ApprovalOutcome::Decided(ApprovalDecision::Denied),
                ApprovalPhase::Denying { feedback },
            ) => feedback,
            _ => None,
        };
        ApprovalRecord {
            call: self.call,
            request: self.request,
            facts: self.facts,
            outcome,
            reason,
        }
    }
}

/// A request whose outcome is known, as the transcript records it on its tool
/// row.
///
/// `reason` is what the person said when they denied it here (deny with a
/// reason); the decision itself stays a plain [`ApprovalDecision::Denied`].
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovalRecord {
    pub call: String,
    pub request: PermissionRequest,
    pub facts: ApprovalFacts,
    pub outcome: ApprovalOutcome,
    pub reason: Option<String>,
}

impl ApprovalRecord {
    #[must_use]
    pub const fn decision(&self) -> Option<ApprovalDecision> {
        match &self.outcome {
            ApprovalOutcome::Decided(d) | ApprovalOutcome::DecidedElsewhere { decision: d, .. } => {
                Some(*d)
            },
            ApprovalOutcome::TimedOut | ApprovalOutcome::NotFound => None,
        }
    }

    // Why: whether the record has a line of its own on the conversation:
    // every outcome but a deny decided here, which the tool's row already
    // says, unless it carries the reason the person gave.
    #[must_use]
    pub fn has_line(&self) -> bool {
        self.outcome != ApprovalOutcome::Decided(ApprovalDecision::Denied) || self.reason.is_some()
    }
}
