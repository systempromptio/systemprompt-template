//! Who else has the document open and where their carets are, with the
//! throttle that paces this user's own caret posts.
//!
//! The server relays at most one state per 100 ms, so a move posts at once
//! when the last post is that old and always posts again 180 ms after the
//! last move, so the final position reaches the others. A peer silent for a
//! minute is no longer drawn.

use systemprompt_identifiers::{DocumentNodeId, UserId};

use systemprompt_drive::collab::session::PresenceMode;

pub const THROTTLE_MS: u64 = 100;
pub const TRAILING_MS: u64 = 180;
pub const STALE_MS: u64 = 60_000;

/// One participant: a person, or an agent acting for that person.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CollabPeerKey {
    pub user: UserId,
    pub agent: Option<String>,
}

impl CollabPeerKey {
    // Why: the row key a face and a caret tag carry, so the palette's follow
    // command names the peer.
    #[must_use]
    pub fn row(&self) -> String {
        self.agent.as_ref().map_or_else(
            || self.user.as_str().to_owned(),
            |agent| format!("{}|{agent}", self.user.as_str()),
        )
    }
}

/// A caret and its selection in one block, as Loro cursor tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabCursor {
    pub block: DocumentNodeId,
    pub anchor: String,
    pub head: String,
}

/// What one awareness event says about a participant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabPeerState {
    pub name: String,
    pub mode: PresenceMode,
    pub cursor: Option<CollabCursor>,
}

/// A participant as last heard from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabPeer {
    pub key: CollabPeerKey,
    pub state: CollabPeerState,
    pub seen: u64,
}

impl CollabPeer {
    #[must_use]
    pub const fn is_agent(&self) -> bool {
        self.key.agent.is_some()
    }
}

/// Every participant heard from, apart from this user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabRoster {
    me: UserId,
    peers: Vec<CollabPeer>,
}

impl CollabRoster {
    #[must_use]
    pub const fn new(me: UserId) -> Self {
        Self {
            me,
            peers: Vec::new(),
        }
    }

    pub fn receive(&mut self, now: u64, key: CollabPeerKey, state: CollabPeerState) {
        if let Some(peer) = self.peers.iter_mut().find(|p| p.key == key) {
            peer.state = state;
            peer.seen = now;
            return;
        }
        self.peers.push(CollabPeer {
            key,
            state,
            seen: now,
        });
    }

    // Why: this user's own id never draws over their selection, but an agent
    // acting for them is a participant of its own.
    fn is_me(&self, key: &CollabPeerKey) -> bool {
        key.agent.is_none() && key.user == self.me
    }

    #[must_use]
    pub fn visible(&self, now: u64) -> Vec<&CollabPeer> {
        self.peers
            .iter()
            .filter(|p| !self.is_me(&p.key) && now.saturating_sub(p.seen) <= STALE_MS)
            .collect()
    }

    // Why: answers whether anyone lapsed, so the host redraws only then.
    pub fn expire(&mut self, now: u64) -> bool {
        let before = self.peers.len();
        self.peers
            .retain(|p| now.saturating_sub(p.seen) <= STALE_MS);
        before != self.peers.len()
    }

    #[must_use]
    pub fn peer(&self, row: &str) -> Option<&CollabPeer> {
        self.peers.iter().find(|p| p.key.row() == row)
    }
}

/// When this user's caret is posted: at once, and once more after the last
/// move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollabThrottle {
    last: Option<u64>,
    trailing: Option<u64>,
}

impl CollabThrottle {
    // Why: answers whether to post now, and when the host must call `due`.
    pub fn moved(&mut self, now: u64) -> (bool, u64) {
        let post = self
            .last
            .is_none_or(|last| now.saturating_sub(last) >= THROTTLE_MS);
        if post {
            self.last = Some(now);
        }
        let wake = now + TRAILING_MS;
        self.trailing = Some(wake);
        (post, wake)
    }

    pub const fn due(&mut self, now: u64) -> bool {
        match self.trailing {
            Some(at) if now >= at => {
                self.trailing = None;
                self.last = Some(now);
                true
            },
            _ => false,
        }
    }
}
