//! The session's clock and connectivity: ticks, going offline and back, the
//! retry the reader asks for, remote updates and leaving.

use systemprompt_identifiers::DocumentEditSessionId;

use super::{CollabEffect as E, CollabLink as L, CollabSession};
use crate::editor::collab::notice::CollabNotice as N;

impl CollabSession {
    pub(super) fn remote(
        &mut self,
        session: &DocumentEditSessionId,
        seq: i64,
        update: Vec<u8>,
        out: &mut Vec<E>,
    ) {
        if self.session.as_ref() != Some(session) || self.joining {
            return;
        }
        // Why: a gap in the sequence means updates were missed; a fresh join
        // brings them in a snapshot.
        if seq > self.seq + 1 {
            self.rejoin(true, N::CatchingUp, out);
            return;
        }
        self.seq = self.seq.max(seq);
        out.push(E::Import(update));
    }

    pub(super) fn tick(&mut self, now: u64, out: &mut Vec<E>) {
        if let L::Reconnecting { at, .. } = self.link
            && now >= at
            && !self.joining
        {
            self.reconnect(out);
            return;
        }
        if self.held_until.is_some_and(|at| now >= at) {
            self.held_until = None;
            self.post(out);
        }
        if self.flush_at.is_some_and(|at| now >= at) {
            self.flush_at = None;
            self.post(out);
        }
    }

    // Why: a reconnect always joins again (the snapshot carries what was
    // missed) and reopens the live channel when it is shut.
    fn reconnect(&mut self, out: &mut Vec<E>) {
        let said = self.said;
        self.rejoin(true, said, out);
        if !self.live_open {
            self.live_open = true;
            out.push(E::OpenLive);
        }
    }

    pub(super) fn online(&mut self, now: u64, online: bool, out: &mut Vec<E>) {
        self.online = online;
        if self.ended() {
            return;
        }
        if !online {
            if matches!(self.link, L::Live | L::Connecting | L::Reconnecting { .. }) {
                self.link = L::Offline;
                self.said = N::Unsaved;
            }
            return;
        }
        if matches!(self.link, L::Offline) {
            self.link = L::Reconnecting {
                attempt: 0,
                at: now,
            };
            self.said = N::Reconnecting;
            if !self.joining {
                self.reconnect(out);
            }
        }
    }

    pub(super) fn retry_now(&mut self, now: u64, out: &mut Vec<E>) {
        match self.link {
            L::Reconnecting { .. } if !self.joining => self.reconnect(out),
            L::Offline if self.online && !self.joining => {
                self.link = L::Reconnecting {
                    attempt: 0,
                    at: now,
                };
                self.reconnect(out);
            },
            L::Live => {
                self.held_until = None;
                self.flush_at = None;
                self.post(out);
            },
            _ => {},
        }
    }

    pub(super) fn leave(&mut self, out: &mut Vec<E>) {
        self.close_live(out);
        self.link = L::Closed;
        self.queue.clear();
        if let Some(session) = self.session.clone() {
            out.push(E::Leave(session));
        }
    }
}
