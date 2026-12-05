//! What the host holds for one open transcript: where loading stands, core's
//! rows, the records of settled approvals and the calls the docks hold, the
//! rows the reader opened, and whether the reader is at the end.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_models::session::time::Ago;
use systemprompt_ui_components::locale::Locale;

use super::approval_model::ApprovalRecord;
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

/// One open transcript's state.
///
/// `denial_rules` names, by call, the rule that held a refused call where the
/// host knows it (core's refusal carries the reason only); `busy` is true while
/// the session's run is in flight (core's `RunPhase::Busy`). `records` are
/// settled approvals, drawn on their calls. `held` names the calls whose
/// request the docks hold: it is derived, written by the host from its
/// `DockState` on every change, and never a second owner of a pending request
/// (the docks are the only one).
#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptState {
    pub load: Load,
    pub rows: TranscriptRows,
    pub records: Vec<ApprovalRecord>,
    pub held: BTreeSet<String>,
    pub expanded: BTreeSet<String>,
    pub following: bool,
    pub unseen: usize,
    pub denial_rules: BTreeMap<String, String>,
    pub shape: Vec<ShapeRow>,
    pub busy: bool,
    // Why: a host that offers message actions draws them, and the row
    // whose Copy was pressed reads Copied until the host clears it.
    pub message_actions: bool,
    pub copied: Option<String>,
    // Why: a failed reply offers Retry only where the host resends on
    // `TranscriptIntent::Retry`; elsewhere the button would do nothing.
    pub retry: bool,
    pub locale: Locale,
    // Why: the artifacts of the session and how each is looked at, owned
    // here so the rows draw them; the text being edited in their filters
    // and form fields sits beside them.
    pub artifacts: systemprompt_ui_sections::artifact::ArtifactState,
    pub artifact_edits: crate::inline_artifact::ArtifactEdits,
}

impl Default for TranscriptState {
    fn default() -> Self {
        Self {
            load: Load::Loading,
            rows: TranscriptRows::default(),
            records: Vec::new(),
            held: BTreeSet::new(),
            expanded: BTreeSet::new(),
            following: true,
            unseen: 0,
            denial_rules: BTreeMap::new(),
            shape: Vec::new(),
            busy: false,
            message_actions: false,
            copied: None,
            retry: false,
            locale: Locale::En,
            artifacts: systemprompt_ui_sections::artifact::ArtifactState::default(),
            artifact_edits: crate::inline_artifact::ArtifactEdits::new(),
        }
    }
}

impl TranscriptState {
    // Why: the part of an intent the view's own state answers (a row opened,
    // a message copied, the end followed again); the host still
    // carries the intent to the session. True when anything changed.
    pub fn apply(&mut self, intent: &TranscriptIntent) -> bool {
        match intent {
            TranscriptIntent::ToggleRow(RowRef(key)) => {
                if !self.expanded.remove(key) {
                    self.expanded.insert(key.clone());
                }
                true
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
            TranscriptIntent::FocusHeld(_)
            | TranscriptIntent::Retry(_)
            | TranscriptIntent::LoadEarlier
            | TranscriptIntent::RetryLoad
            | TranscriptIntent::RevertTo(_)
            | TranscriptIntent::OpenReference(_)
            | TranscriptIntent::Artifact(_) => false,
        }
    }

    // Why: messages that arrive while the reader is scrolled up are counted,
    // so the affordance can say how many wait below; a tool call, a caption
    // or a day separator is not a message.
    pub fn set_rows(&mut self, rows: TranscriptRows) {
        if !self.following {
            let known: BTreeSet<&str> = self.rows.rows.iter().map(|r| r.key.as_str()).collect();
            self.unseen += rows
                .rows
                .iter()
                .filter(|r| is_message(&r.kind) && !known.contains(r.key.as_str()))
                .count();
        }
        self.rows = rows;
    }

    pub const fn set_following(&mut self, at_end: bool) {
        self.following = at_end;
        if at_end {
            self.unseen = 0;
        }
    }

    // Why: the docks settled a request; its record replaces any earlier
    // one for the call, so a call keeps one record.
    pub fn record_outcome(&mut self, record: ApprovalRecord) {
        self.records.retain(|r| r.call != record.call);
        self.records.push(record);
    }

    // Why: the host writes the calls its docks hold after every change;
    // true when the set moved, so the host knows to rebuild the rows.
    pub fn set_held(&mut self, held: BTreeSet<String>) -> bool {
        if self.held == held {
            return false;
        }
        self.held = held;
        true
    }

    #[must_use]
    pub fn record(&self, call: &str) -> Option<&ApprovalRecord> {
        self.records.iter().find(|r| r.call == call)
    }

    #[must_use]
    pub fn is_held(&self, call: &str) -> bool {
        self.held.contains(call)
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

const fn is_message(kind: &RowKind) -> bool {
    matches!(kind, RowKind::User { .. } | RowKind::Assistant { .. })
}

#[cfg(test)]
mod tests {
    use super::TranscriptState;
    use crate::transcript::{Row, RowKind, TranscriptRows};

    fn user(key: &str) -> Row {
        Row {
            key: key.to_owned(),
            kind: RowKind::User {
                text: "hello".to_owned(),
                files: Vec::new(),
                ago_ms: 0,
                at_ms: 0,
            },
        }
    }

    fn compacted(key: &str) -> Row {
        Row {
            key: key.to_owned(),
            kind: RowKind::Compacted,
        }
    }

    #[test]
    fn only_new_messages_count_as_unseen() {
        let mut state = TranscriptState {
            rows: TranscriptRows {
                rows: vec![user("m1")],
                ..TranscriptRows::default()
            },
            ..TranscriptState::default()
        };
        state.set_following(false);
        state.set_rows(TranscriptRows {
            rows: vec![user("m1"), compacted("p1"), compacted("p2"), user("m2")],
            ..TranscriptRows::default()
        });
        assert_eq!(state.unseen, 1);
    }
}
