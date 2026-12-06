//! One joined document: the session, the replica behind the editor, who
//! else is here, the edits not yet acknowledged and the session's clock.

use std::collections::VecDeque;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use systemprompt_drive::client::CollabJoined;
use systemprompt_drive::collab::session::{CollabMode, CollabSession};
use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_ui_views::components::editor::{DocPos, EditOp};
use systemprompt_ui_views::editor::LiveSource;
use systemprompt_ui_views::editor::collab::{CollabRoster, CollabThrottle};

#[derive(Debug, Clone)]
pub(super) struct Unsent {
    pub(super) update: Vec<u8>,
    pub(super) ops: Vec<EditOp>,
}

/// The live edit session of one document as this window holds it.
#[derive(Debug)]
pub struct LiveEdit {
    pub id: DocumentId,
    pub wanted: CollabMode,
    // Why: this session's place in the window's count; an answer naming
    // another belongs to a session the document had before.
    pub generation: u64,
    pub session: CollabSession,
    pub source: Option<LiveSource>,
    pub roster: CollabRoster,
    pub(super) joined: Option<Box<CollabJoined>>,
    pub(super) unsent: VecDeque<Unsent>,
    pub(super) throttle: CollabThrottle,
    pub(super) caret: Option<DocPos>,
    // Why: the caret moved before the join answered; posted once it does.
    pub(super) caret_held: bool,
    // Why: an update left this window in the session, so a refused leave
    // may have lost it.
    pub(super) sent: bool,
    started: Instant,
    now: u64,
}

impl LiveEdit {
    #[must_use]
    pub(super) fn new(id: DocumentId, me: UserId, wanted: CollabMode, generation: u64) -> Self {
        let started = Instant::now();
        // Why: the contention jitter's seed differs per window and per
        // opening, so two contenders spread out.
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let seed = id
            .as_str()
            .bytes()
            .fold(u64::from(wall), |h, b| h.rotate_left(5) ^ u64::from(b));
        Self {
            id,
            wanted,
            generation,
            session: CollabSession::new(wanted, seed),
            source: None,
            roster: CollabRoster::new(me),
            joined: None,
            unsent: VecDeque::new(),
            throttle: CollabThrottle::default(),
            caret: None,
            caret_held: false,
            sent: false,
            started,
            now: 0,
        }
    }

    // Why: the session's clock in milliseconds; it never runs backwards, and
    // a timer that fell due moves it at least to its own reading.
    pub(super) fn now(&mut self) -> u64 {
        let elapsed = self
            .started
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX);
        self.now = self.now.max(elapsed);
        self.now
    }

    pub(super) fn reach(&mut self, at: u64) {
        self.now = self.now.max(at);
    }

    #[must_use]
    pub const fn clock(&self) -> u64 {
        self.now
    }
}
