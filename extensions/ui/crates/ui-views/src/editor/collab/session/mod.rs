//! One live editing session over core's collab routes, as a pure state
//! machine: join (falling back from edit to comment to view), post local
//! updates one at a time in the order they were made, follow the live
//! channel, and join again whenever the server says the replica is out of
//! step.
//!
//! The cadence is the web workspace's and core's live client's: a run of
//! keystrokes is coalesced for 60 ms; a failed post is retried after 3 s; a
//! contended post waits the server's `retry_after` (3 s when it gave none)
//! plus up to a quarter more, so contenders spread out; a dropped live
//! channel is reopened after 1 s, doubling to at most 30 s. Offline, edits
//! queue and flush in order once a join answers again.

mod step;
mod timers;

use std::collections::VecDeque;

use systemprompt_identifiers::DocumentEditSessionId;

use super::access::{CollabAccess, CollabMode, PresenceMode};
use super::notice::CollabNotice;

pub const FLUSH_MS: u64 = 60;
pub const RETRY_MS: u64 = 3000;
pub const FIRST_BACKOFF_MS: u64 = 1000;
pub const MAX_BACKOFF_MS: u64 = 30_000;

#[must_use]
pub fn backoff(attempt: u32) -> u64 {
    // Why: a plain shift drops the bits it pushes past 64 and comes back as
    // zero (1000 << 61); the doubling is multiplied so an overflow caps.
    1u64.checked_shl(attempt)
        .and_then(|factor| FIRST_BACKOFF_MS.checked_mul(factor))
        .map_or(MAX_BACKOFF_MS, |wait| wait.min(MAX_BACKOFF_MS))
}

/// Where the session's connection stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollabLink {
    Idle,
    Connecting,
    Live,
    Reconnecting { attempt: u32, at: u64 },
    Offline,
    Revoked,
    Unavailable,
    Closed,
}

/// A join's answer, as the host read it from the collab route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabJoinAnswer {
    pub session: DocumentEditSessionId,
    pub seq: i64,
    pub level: CollabAccess,
}

/// Why a post was refused, typed by what the session does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollabPushRefusal {
    Contended { retry_after_ms: Option<u64> },
    Rejoin,
    Rejected,
    Revoked,
    Failed,
}

/// What the document's live channel said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollabLiveSignal {
    Opened,
    Update {
        session: DocumentEditSessionId,
        seq: i64,
        update: Vec<u8>,
    },
    Resync,
    Revoked,
    Dropped,
}

/// What the host tells the session; `Tick` follows a [`CollabEffect::Wake`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollabEvent {
    Start,
    Joined(CollabJoinAnswer),
    JoinForbidden,
    JoinFailed,
    Local(Vec<u8>),
    Pushed { seq: i64, missing: Option<Vec<u8>> },
    PushRefused(CollabPushRefusal),
    Live(CollabLiveSignal),
    Online(bool),
    Tick,
    RetryNow,
    Leave,
}

/// What the session asks the host to do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollabEffect {
    Join(CollabMode),
    OpenLive,
    CloseLive,
    // Why: one update at a time; the host sends it with the replica's version.
    Push {
        session: DocumentEditSessionId,
        update: Vec<u8>,
    },
    Import(Vec<u8>),
    // Why: open the replica again from the join's snapshot under its new peer
    // and write `carry` (the unsent edits, oldest first) again on top.
    Reset {
        carry: Vec<Vec<u8>>,
    },
    Announce(PresenceMode),
    Leave(DocumentEditSessionId),
    Wake(u64),
}

/// One live session's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabSession {
    wanted: CollabMode,
    trying: CollabMode,
    mode: Option<CollabMode>,
    level: Option<CollabAccess>,
    session: Option<DocumentEditSessionId>,
    seq: i64,
    link: CollabLink,
    said: CollabNotice,
    queue: VecDeque<Vec<u8>>,
    busy: bool,
    joining: bool,
    live_open: bool,
    online: bool,
    held_until: Option<u64>,
    flush_at: Option<u64>,
    rng: u64,
}

impl CollabSession {
    // Why: `seed` drives the contention jitter, so a test can replay it.
    #[must_use]
    pub const fn new(wanted: CollabMode, seed: u64) -> Self {
        Self {
            wanted,
            trying: wanted,
            mode: None,
            level: None,
            session: None,
            seq: 0,
            link: CollabLink::Idle,
            said: CollabNotice::Connecting,
            queue: VecDeque::new(),
            busy: false,
            joining: false,
            live_open: false,
            online: true,
            held_until: None,
            flush_at: None,
            rng: seed | 1,
        }
    }

    #[must_use]
    pub const fn link(&self) -> CollabLink {
        self.link
    }

    #[must_use]
    pub const fn mode(&self) -> Option<CollabMode> {
        self.mode
    }

    #[must_use]
    pub const fn level(&self) -> Option<CollabAccess> {
        self.level
    }

    #[must_use]
    pub const fn session(&self) -> Option<&DocumentEditSessionId> {
        self.session.as_ref()
    }

    #[must_use]
    pub const fn seq(&self) -> i64 {
        self.seq
    }

    #[must_use]
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    // Why: whether the body takes typing; a revoked or read-only session
    // shows the document still, without a caret field.
    #[must_use]
    pub fn editable(&self) -> bool {
        self.mode == Some(CollabMode::Edit)
            && self.level.is_some_and(|l| l.permits(CollabAccess::Edit))
            && !matches!(
                self.link,
                CollabLink::Revoked | CollabLink::Unavailable | CollabLink::Closed
            )
    }

    #[must_use]
    pub fn notice(&self) -> CollabNotice {
        match self.link {
            CollabLink::Offline => CollabNotice::Offline {
                waiting: self.queue.len(),
            },
            CollabLink::Revoked => CollabNotice::Revoked,
            CollabLink::Unavailable => CollabNotice::Unavailable,
            _ if self.said == CollabNotice::Saved => match self.mode {
                Some(CollabMode::View) => CollabNotice::ReadOnly,
                Some(CollabMode::Comment) => CollabNotice::CommentOnly,
                _ => CollabNotice::Saved,
            },
            _ => self.said,
        }
    }

    // Why: xorshift, a quarter of `wait` at most, as the web's jitter.
    const fn jitter(&mut self, wait: u64) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        let quarter = wait / 4;
        if quarter == 0 { 0 } else { x % quarter }
    }
}
