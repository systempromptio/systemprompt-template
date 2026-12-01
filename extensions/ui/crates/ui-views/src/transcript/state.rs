//! What the host holds for one open transcript: where loading stands, core's
//! rows, the approvals awaiting an answer, the rows the reader opened, and
//! whether the reader is at the end.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_screens::governance::Ago;
use systemprompt_screens::optimistic::QueueView;

use super::approval_model::{ApprovalPhase, PendingApproval};
use super::rows::{RowKind, TranscriptRows};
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
    Empty,
    // Why: The rows of the read `since` ago, kept after a later one failed for
    // `cause`.
    Stale {
        since: Ago,
        cause: String,
    },
    // Why: The stream dropped and is being followed again from its last
    // event; `attempt` counts the tries since that event.
    Reconnecting {
        attempt: u32,
    },
    // Why: The stream is closed while the app is in the background, and is
    // followed again from its last event when the app returns.
    Paused,
    // Why: The stream ended failed for `cause`; the rows read so far stay and
    // Try again follows it again.
    Interrupted {
        cause: String,
    },
    // Why: The instance refused to open the session, for `cause`; trying again
    // would be refused the same way.
    Refused {
        cause: String,
    },
}

/// When the content shown offline was saved, the clock it is read against,
/// and why the live session is out of reach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub at_ms: i64,
    pub now_ms: i64,
    pub cause: String,
}

/// What a row of a saved transcript was, for the loading shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    User,
    Reply,
    Tool,
    Other,
}

/// One row of the last saved transcript: its kind and its measured height,
/// so loading draws the shape the content will fill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeRow {
    pub kind: ShapeKind,
    pub height: f32,
}

/// One open transcript's state. `denial_rules` names, by call, the rule
/// that held a refused call where the host knows it (core's refusal carries
/// the reason only); `queue` is core's offline outbox as data; `busy` is
/// true while the session's run is in flight (core's `RunPhase::Busy`).
#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptState {
    pub load: Load,
    pub rows: TranscriptRows,
    pub approvals: Vec<PendingApproval>,
    pub expanded: BTreeSet<String>,
    pub following: bool,
    pub unseen: usize,
    pub denial_rules: BTreeMap<String, String>,
    pub saved: Option<Saved>,
    pub queue: Option<QueueView>,
    pub shape: Vec<ShapeRow>,
    pub busy: bool,
    // Why: a host that offers message actions draws them, and the row
    // whose Copy was pressed reads Copied until the host clears it.
    pub message_actions: bool,
    pub copied: Option<String>,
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
            denial_rules: BTreeMap::new(),
            saved: None,
            queue: None,
            shape: Vec::new(),
            busy: false,
            message_actions: false,
            copied: None,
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
            TranscriptIntent::Deny(RowRef(call))
            | TranscriptIntent::DenyWithFeedback(RowRef(call), _) => {
                self.answer(call, ApprovalPhase::Denying)
            },
            TranscriptIntent::AlwaysAllow(RowRef(call)) => {
                self.step(call, ApprovalPhase::ConfirmingAlways, |p| {
                    matches!(p, ApprovalPhase::Asking | ApprovalPhase::Refused { .. })
                })
            },
            TranscriptIntent::CancelAlways(RowRef(call)) => {
                self.step(call, ApprovalPhase::Asking, |p| {
                    matches!(p, ApprovalPhase::ConfirmingAlways)
                })
            },
            TranscriptIntent::ApproveAlways(RowRef(call)) => {
                self.step(call, ApprovalPhase::ApprovingAlways, |p| {
                    matches!(p, ApprovalPhase::ConfirmingAlways)
                })
            },
            TranscriptIntent::JumpToEnd => {
                self.following = true;
                self.unseen = 0;
                true
            },
            TranscriptIntent::CopyMessage(RowRef(message)) => {
                self.copied = Some(message.clone());
                true
            },
            TranscriptIntent::Retry(_)
            | TranscriptIntent::LoadEarlier
            | TranscriptIntent::RetryLoad
            | TranscriptIntent::RevertTo(_) => false,
        }
    }

    fn answer(&mut self, call: &str, phase: ApprovalPhase) -> bool {
        self.step(call, phase, |p| {
            matches!(p, ApprovalPhase::Asking | ApprovalPhase::Refused { .. })
        })
    }

    // Why: a request moves only from the phases that offer the press, so a
    // second press on an answer in flight or settled sends nothing new.
    fn step(&mut self, call: &str, to: ApprovalPhase, from: fn(&ApprovalPhase) -> bool) -> bool {
        match self.approvals.iter_mut().find(|a| a.call == call) {
            Some(approval) if from(&approval.phase) => {
                approval.phase = to;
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

    // Why: the instance recorded an outcome (here, on another client, or a
    // timeout); the card stays, settled, until the host drops it.
    pub fn settle(&mut self, call: &str, phase: ApprovalPhase) {
        if let Some(approval) = self.approvals.iter_mut().find(|a| a.call == call) {
            approval.phase = phase;
        }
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

    // Why: a run is in flight and nothing of its reply has arrived since
    // the person's last message, so the transcript holds the reply's place.
    #[must_use]
    pub fn awaits_reply(&self) -> bool {
        self.busy
            && self
                .rows
                .rows
                .iter()
                .rev()
                .find(|row| !matches!(row.kind, RowKind::Day { .. } | RowKind::Earlier { .. }))
                .is_some_and(|row| matches!(row.kind, RowKind::User { .. }))
    }

    #[must_use]
    pub fn is_expanded(&self, key: &str) -> bool {
        self.expanded.contains(key)
    }
}
