//! What the host holds for one open transcript: where loading stands, core's
//! rows, the approvals awaiting an answer, the rows the reader opened, and
//! whether the reader is at the end.

use std::collections::BTreeSet;

use super::approval::{ApprovalPhase, PendingApproval};
use super::rows::TranscriptRows;
use super::{RowRef, TranscriptIntent};

/// Where reading the session stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Load {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
    Offline,
}

/// One open transcript's state.
#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptState {
    pub load: Load,
    pub rows: TranscriptRows,
    pub approvals: Vec<PendingApproval>,
    pub expanded: BTreeSet<String>,
    pub following: bool,
    pub unseen: usize,
}

impl Default for TranscriptState {
    fn default() -> Self {
        Self {
            load: Load::Loading,
            rows: TranscriptRows::default(),
            approvals: Vec::new(),
            expanded: BTreeSet::new(),
            following: true,
            unseen: 0,
        }
    }
}

impl TranscriptState {
    // Why: the part of an intent the view's own state answers (a row opened,
    // an answer drawn in flight, the end followed again); the host still
    // carries the intent to the session. True when anything changed.
    pub fn apply(&mut self, intent: &TranscriptIntent) -> bool {
        match intent {
            TranscriptIntent::ToggleRow(RowRef(key)) => {
                if !self.expanded.remove(key) {
                    self.expanded.insert(key.clone());
                }
                true
            },
            TranscriptIntent::Approve(RowRef(call)) => self.answer(call, ApprovalPhase::Approving),
            TranscriptIntent::Deny(RowRef(call)) => self.answer(call, ApprovalPhase::Denying),
            TranscriptIntent::JumpToEnd => {
                self.following = true;
                self.unseen = 0;
                true
            },
            TranscriptIntent::Retry(_)
            | TranscriptIntent::LoadEarlier
            | TranscriptIntent::RetryLoad => false,
        }
    }

    fn answer(&mut self, call: &str, phase: ApprovalPhase) -> bool {
        match self.approvals.iter_mut().find(|a| a.call == call) {
            Some(approval) if !approval.phase.in_flight() => {
                approval.phase = phase;
                true
            },
            _ => false,
        }
    }

    // Why: rows that arrive while the reader is scrolled up are counted, so
    // the affordance can say how many wait below.
    pub fn set_rows(&mut self, rows: TranscriptRows) {
        if !self.following {
            self.unseen += rows.len().saturating_sub(self.rows.len());
        }
        self.rows = rows;
    }

    pub fn set_following(&mut self, at_end: bool) {
        self.following = at_end;
        if at_end {
            self.unseen = 0;
        }
    }

    // Why: the server confirmed the answer; the request leaves the list.
    pub fn confirm(&mut self, call: &str) {
        self.approvals.retain(|a| a.call != call);
    }

    // Why: the server refused the answer; the request rolls back to asking,
    // with the cause shown on it.
    pub fn refuse(&mut self, call: &str, cause: impl Into<String>) {
        if let Some(approval) = self.approvals.iter_mut().find(|a| a.call == call) {
            approval.phase = ApprovalPhase::Refused {
                cause: cause.into(),
            };
        }
    }

    #[must_use]
    pub fn approval(&self, call: &str) -> Option<&PendingApproval> {
        self.approvals.iter().find(|a| a.call == call)
    }

    #[must_use]
    pub fn is_expanded(&self, key: &str) -> bool {
        self.expanded.contains(key)
    }
}
