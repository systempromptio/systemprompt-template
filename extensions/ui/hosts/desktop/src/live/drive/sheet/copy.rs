//! One live document's replica and the collab session that carries its
//! updates, shared by the workbook and the deck.

use std::collections::VecDeque;

use systemprompt_drive::collab::{LiveModelError, LiveReplica};
use systemprompt_ui_views::editor::collab::{
    CollabEffect, CollabEvent, CollabJoinAnswer, CollabMode, CollabSession,
};

/// A live document's replica, the join's snapshot it reopens from, and its
/// session.
#[derive(Debug)]
pub struct LiveCopy {
    replica: Option<LiveReplica>,
    snapshot: Vec<u8>,
    session: CollabSession,
}

/// Why a live document could not take a change.
#[derive(Debug, thiserror::Error)]
pub enum LiveCopyError {
    #[error("the live document refused the change: {0}")]
    Model(#[from] LiveModelError),
}

/// One step's leavings: the effects the transport carries, and whether the
/// replica changed under the view.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LiveCopyStep {
    pub effects: Vec<CollabEffect>,
    pub changed: bool,
}

impl LiveCopy {
    #[must_use]
    pub const fn new(mode: CollabMode, seed: u64) -> Self {
        Self {
            replica: None,
            snapshot: Vec::new(),
            session: CollabSession::new(mode, seed),
        }
    }

    #[must_use]
    pub const fn replica(&self) -> Option<&LiveReplica> {
        self.replica.as_ref()
    }

    pub const fn replica_mut(&mut self) -> Option<&mut LiveReplica> {
        self.replica.as_mut()
    }

    #[must_use]
    pub const fn session(&self) -> &CollabSession {
        &self.session
    }

    #[must_use]
    pub fn editable(&self) -> bool {
        self.replica.is_some() && self.session.editable()
    }

    pub fn start(&mut self, now: u64) -> Result<LiveCopyStep, LiveCopyError> {
        self.hear(now, CollabEvent::Start)
    }

    // Why: a join answers with the snapshot and the peer this replica writes
    // under; the replica opens from them before the session hears the join.
    pub fn joined(
        &mut self,
        now: u64,
        snapshot: Vec<u8>,
        peer: u64,
        answer: CollabJoinAnswer,
    ) -> Result<LiveCopyStep, LiveCopyError> {
        self.replica = Some(LiveReplica::open(&snapshot, peer)?);
        self.snapshot = snapshot;
        let mut step = self.hear(now, CollabEvent::Joined(answer))?;
        step.changed = true;
        Ok(step)
    }

    // Why: an import and a reset touch the replica here; every other effect
    // is the transport's. A reset writes the held updates over the fresh
    // snapshot and hands each back to the session as local, so the edits
    // made before the rejoin leave again, in the order they were made.
    pub fn hear(&mut self, now: u64, event: CollabEvent) -> Result<LiveCopyStep, LiveCopyError> {
        let mut step = LiveCopyStep::default();
        let mut pending = VecDeque::from([event]);
        while let Some(event) = pending.pop_front() {
            for effect in self.session.apply(now, event) {
                match effect {
                    CollabEffect::Import(update) => {
                        if let Some(replica) = self.replica.as_mut() {
                            replica.apply_update(&update)?;
                            step.changed = true;
                        }
                    },
                    CollabEffect::Reset { carry } => {
                        let peer = self.replica.as_ref().map_or(0, LiveReplica::peer);
                        let mut fresh = LiveReplica::open(&self.snapshot, peer)?;
                        for update in carry {
                            fresh.apply_update(&update)?;
                            pending.push_back(CollabEvent::Local(update));
                        }
                        self.replica = Some(fresh);
                        step.changed = true;
                    },
                    other => step.effects.push(other),
                }
            }
        }
        Ok(step)
    }

    // Why: this peer's unsent operations reach the session as one local
    // update; the session coalesces and posts them.
    pub fn send(&mut self, now: u64) -> Result<LiveCopyStep, LiveCopyError> {
        let update = match self.replica.as_mut() {
            Some(replica) => replica.take_update()?,
            None => None,
        };
        update.map_or_else(
            || Ok(LiveCopyStep::default()),
            |update| self.hear(now, CollabEvent::Local(update)),
        )
    }
}

// Why: the host's clock in milliseconds, which the session's timers count in.
#[must_use]
pub fn clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}
