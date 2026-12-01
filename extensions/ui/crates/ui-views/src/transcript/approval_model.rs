//! An approval request as the transcript and the dock hold it: the request,
//! the facts around it, and where its answer stands.

use systemprompt_screens::tools::PermissionRequest;

/// How an answer was recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    Allowed,
    AllowedForSession,
    AllowedAlways,
    Denied,
}

/// Where an answer to a request stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ApprovalPhase {
    #[default]
    Asking,
    Approving,
    Denying,
    ConfirmingAlways,
    ApprovingAlways,
    Refused {
        cause: String,
    },
    Queued(ApprovalDecision),
    Decided(ApprovalDecision),
    DecidedElsewhere {
        decision: ApprovalDecision,
        by: Option<String>,
    },
    TimedOut,
    NotFound,
}

impl ApprovalPhase {
    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(
            self,
            Self::Approving | Self::Denying | Self::ApprovingAlways | Self::Queued(_)
        )
    }

    #[must_use]
    pub const fn is_settled(&self) -> bool {
        matches!(
            self,
            Self::Decided(_) | Self::DecidedElsewhere { .. } | Self::TimedOut | Self::NotFound
        )
    }
}

/// What the instance's approval view says about a request beyond the
/// gate's question: the agent that asked, the rule that held the call, and
/// how long until it lapses. The host fills what core carries (the phone
/// view's agent and expiry); a missing fact is not drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalFacts {
    pub agent: Option<String>,
    pub rule: Option<String>,
    pub lapses_in_ms: Option<i64>,
    pub decided_at_ms: Option<i64>,
}

/// A request from core awaiting the person's answer, keyed by its tool call.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingApproval {
    pub call: String,
    pub request: PermissionRequest,
    pub facts: ApprovalFacts,
    pub phase: ApprovalPhase,
}

impl PendingApproval {
    // Why: the root an Always answer widens to, as core's request names it.
    #[must_use]
    pub fn root(&self) -> Option<String> {
        (!self.request.always.is_empty()).then(|| self.request.always.join("\n"))
    }
}
