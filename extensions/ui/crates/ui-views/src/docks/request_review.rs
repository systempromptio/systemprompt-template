//! The review that holds the composer's place while a session stays
//! reverted: the engine makes the revert final on the next prompt, so the
//! person restores or carries on from here before writing again.

use crate::transcript::RowRef;

/// Where the review stands: reverted and waiting, a restore in flight, or
/// a restore the engine refused, with its cause.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ReviewPhase {
    #[default]
    Reverted,
    Restoring,
    Refused {
        cause: String,
    },
}

/// A reverted session under review, by the session's id, and the message
/// it was reverted to where the host knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingReview {
    pub id: RowRef,
    pub session: String,
    pub message: Option<String>,
    pub phase: ReviewPhase,
}

impl PendingReview {
    #[must_use]
    pub fn new(session: impl Into<String>, message: Option<String>) -> Self {
        let session = session.into();
        Self {
            id: RowRef(format!("review-{session}")),
            session,
            message,
            phase: ReviewPhase::Reverted,
        }
    }

    #[must_use]
    pub const fn in_flight(&self) -> bool {
        matches!(self.phase, ReviewPhase::Restoring)
    }
}
