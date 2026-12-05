//! The phones this desktop holds a session with, live or waiting to resume.
//!
//! One [`PhoneLink`] per phone: a newer session of the same phone closes the
//! older. A link whose line ended keeps its session for ten minutes, the
//! window a phone has to resume it; after that the sweep closes it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use systemprompt::engine::store::SessionId;
use systemprompt::remote_protocol::RemoteSessionId;
use systemprompt::remote_protocol::desktop::LineId;
use systemprompt::remote_protocol::error::RemoteResult;
use systemprompt::remote_protocol::keys::PublicKey;
use systemprompt::remote_protocol::peer::Peer;
use systemprompt::remote_wire::PeerId;
use systemprompt::traits::OwnedTask;

use super::lines::TunnelLines;

pub(super) const RESUME_EXPIRY: Duration = Duration::from_mins(10);
pub(super) const MAX_BODY: usize = 64 * 1024;

#[derive(Debug, Default)]
struct Outbox {
    bytes: Vec<u8>,
    finish: bool,
}

#[derive(Debug)]
pub(super) struct LinkState {
    pub(super) peer: Peer,
    pub(super) line: Option<LineId>,
    pub(super) generation: u64,
    pub(super) detached_at: Option<Instant>,
    pub(super) bodies: HashMap<u32, Vec<u8>>,
    pub(super) events: Option<u32>,
    pub(super) opened: HashSet<SessionId>,
    pub(super) since: HashMap<SessionId, i64>,
    pub(super) withheld: HashSet<SessionId>,
    outboxes: HashMap<u32, Outbox>,
}

impl LinkState {
    // Why: writes what the stream's credit allows; the rest waits for its Credit
    // event.
    pub(super) fn put(&mut self, stream: u32, bytes: &[u8], finish: bool) {
        let outbox = self.outboxes.entry(stream).or_default();
        outbox.bytes.extend_from_slice(bytes);
        outbox.finish |= finish;
        self.drain(stream);
    }

    pub(super) fn drain(&mut self, stream: u32) {
        let Some(outbox) = self.outboxes.get_mut(&stream) else {
            return;
        };
        let mux = self.peer.mux_mut();
        match mux.write(stream, &outbox.bytes) {
            Ok(written) => {
                outbox.bytes.drain(..written);
            },
            Err(error) => {
                tracing::debug!(stream, %error, "a phone stream closed before its answer");
                self.outboxes.remove(&stream);
                return;
            },
        }
        if outbox.bytes.is_empty() && outbox.finish {
            if let Err(error) = mux.finish(stream) {
                tracing::debug!(stream, %error, "a phone stream could not be finished");
            }
            self.outboxes.remove(&stream);
        }
    }

    pub(super) fn forget_stream(&mut self, stream: u32) {
        self.bodies.remove(&stream);
        self.outboxes.remove(&stream);
        if self.events == Some(stream) {
            self.events = None;
        }
    }

    // Why: seals what the session queued and hands it to the socket in nonce order,
    // under this lock.
    pub(super) fn flush(&mut self, lines: &TunnelLines, now: u64) -> RemoteResult<()> {
        let sealed = self.peer.flush(now)?;
        match self.line {
            Some(line) if self.peer.is_connected() => lines.send_sealed(line, sealed),
            _ => Ok(()),
        }
    }
}

#[derive(Debug)]
pub(super) struct PhoneLink {
    pub(super) key: PublicKey,
    pub(super) connected_at: i64,
    state: Mutex<LinkState>,
    follower: Mutex<Option<OwnedTask<()>>>,
}

impl PhoneLink {
    pub(super) fn new(key: PublicKey, peer: Peer, line: LineId) -> Self {
        let generation = peer.generation();
        Self {
            key,
            connected_at: super::shared::now_ms().cast_signed(),
            state: Mutex::new(LinkState {
                peer,
                line: Some(line),
                generation,
                detached_at: None,
                bodies: HashMap::new(),
                events: None,
                opened: HashSet::new(),
                since: HashMap::new(),
                withheld: HashSet::new(),
                outboxes: HashMap::new(),
            }),
            follower: Mutex::new(None),
        }
    }

    pub(super) fn state(&self) -> MutexGuard<'_, LinkState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn follow(&self, task: Option<OwnedTask<()>>) {
        *self.follower.lock().unwrap_or_else(PoisonError::into_inner) = task;
    }

    pub(super) fn is_followed(&self) -> bool {
        self.follower
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|task| !task.is_finished())
    }

    // Why: the line's reader is over; the session waits to be resumed.
    pub(super) fn detach(&self, generation: u64) {
        let mut state = self.state();
        if state.peer.detach(generation) {
            state.line = None;
            state.detached_at = Some(Instant::now());
        }
    }

    // Why: the answer is whether this call ended a live session.
    pub(super) fn close(&self, lines: Option<&TunnelLines>, reason: &str, now: u64) -> bool {
        self.follow(None);
        let (was_live, line, closed) = {
            let mut state = self.state();
            let was_live = state.peer.closed().is_none();
            (was_live, state.line, state.peer.close(reason, now))
        };
        match closed {
            Ok(sealed) => {
                if let (Some(lines), Some(line)) = (lines, line)
                    && let Err(error) = lines.send_sealed(line, sealed)
                {
                    tracing::debug!(%error, "a phone did not hear why its session closed");
                }
            },
            Err(error) => tracing::debug!(%error, "a phone session was already closed"),
        }
        was_live
    }

    fn resumable(&self, id: &RemoteSessionId) -> Option<u32> {
        let state = self.state();
        let session = state.peer.session();
        let fresh = state
            .detached_at
            .is_none_or(|at| at.elapsed() < RESUME_EXPIRY);
        (session.id() == id && state.peer.closed().is_none() && fresh).then(|| session.received())
    }

    fn expired(&self) -> bool {
        let state = self.state();
        state.peer.closed().is_some()
            || state
                .detached_at
                .is_some_and(|at| at.elapsed() >= RESUME_EXPIRY)
    }
}

#[derive(Debug, Default)]
pub(super) struct PeerBook {
    links: Mutex<HashMap<PeerId, Arc<PhoneLink>>>,
}

impl PeerBook {
    fn links(&self) -> MutexGuard<'_, HashMap<PeerId, Arc<PhoneLink>>> {
        self.links.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn get(&self, phone: &PeerId) -> Option<Arc<PhoneLink>> {
        self.links().get(phone).cloned()
    }

    pub(super) fn insert(&self, link: Arc<PhoneLink>) -> Option<Arc<PhoneLink>> {
        self.links().insert(link.key.peer_id(), link)
    }

    pub(super) fn remove(&self, phone: &PeerId) -> Option<Arc<PhoneLink>> {
        self.links().remove(phone)
    }

    pub(super) fn all(&self) -> Vec<Arc<PhoneLink>> {
        self.links().values().cloned().collect()
    }

    pub(super) fn session(&self, id: &RemoteSessionId, phone: &PublicKey) -> Option<u32> {
        let link = self.get(&phone.peer_id())?;
        if &link.key != phone {
            return None;
        }
        link.resumable(id)
    }

    // Why: sessions past the resume window close for good.
    pub(super) fn sweep(&self) -> Vec<Arc<PhoneLink>> {
        let mut links = self.links();
        let expired: Vec<PeerId> = links
            .iter()
            .filter(|(_, link)| link.expired())
            .map(|(phone, _)| *phone)
            .collect();
        let swept = expired
            .iter()
            .filter_map(|phone| links.remove(phone))
            .collect();
        drop(links);
        swept
    }
}
