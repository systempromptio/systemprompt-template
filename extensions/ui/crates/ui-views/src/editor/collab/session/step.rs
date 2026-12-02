//! The session's transitions: one event in, the effects out.

use super::{
    CollabEffect as E, CollabEvent, CollabJoinAnswer, CollabLink as L, CollabLiveSignal,
    CollabPushRefusal, CollabSession, FLUSH_MS, RETRY_MS, backoff,
};
use crate::editor::collab::access::{CollabAccess, CollabMode};
use crate::editor::collab::notice::CollabNotice as N;

impl CollabSession {
    // Why: `now` is the host's clock in milliseconds; every timer the session
    // needs comes back as a `Wake` the host answers with `Tick`.
    pub fn apply(&mut self, now: u64, event: CollabEvent) -> Vec<E> {
        let mut out = Vec::new();
        if matches!(self.link, L::Closed) {
            return out;
        }
        match event {
            CollabEvent::Start => self.start(&mut out),
            CollabEvent::Joined(answer) => self.joined(answer, &mut out),
            CollabEvent::JoinForbidden => self.forbidden(&mut out),
            CollabEvent::JoinFailed => self.join_failed(now, &mut out),
            CollabEvent::Local(update) => self.local(now, update, &mut out),
            CollabEvent::Pushed { seq, missing } => self.pushed(now, seq, missing, &mut out),
            CollabEvent::PushRefused(why) => self.refused(now, why, &mut out),
            CollabEvent::Live(signal) => self.live(now, signal, &mut out),
            CollabEvent::Online(online) => self.online(now, online, &mut out),
            CollabEvent::Tick => self.tick(now, &mut out),
            CollabEvent::RetryNow => self.retry_now(now, &mut out),
            CollabEvent::Leave => self.leave(&mut out),
        }
        out
    }

    pub(super) const fn ended(&self) -> bool {
        matches!(self.link, L::Revoked | L::Unavailable | L::Closed)
    }

    fn start(&mut self, out: &mut Vec<E>) {
        if !matches!(self.link, L::Idle) {
            return;
        }
        self.link = L::Connecting;
        self.said = N::Connecting;
        self.join(out);
    }

    fn join(&mut self, out: &mut Vec<E>) {
        self.joining = true;
        self.trying = self.wanted;
        self.held_until = None;
        self.flush_at = None;
        out.push(E::Join(self.trying));
    }

    fn joined(&mut self, answer: CollabJoinAnswer, out: &mut Vec<E>) {
        if !self.joining || self.ended() {
            return;
        }
        let mode = self.trying;
        self.joining = false;
        self.busy = false;
        self.session = Some(answer.session);
        self.seq = answer.seq;
        self.level = Some(answer.level);
        self.mode = Some(mode);
        // Why: access can change while offline; unsent edits are written
        // again only when this join still grants edit, or core would refuse.
        let may_carry = mode == CollabMode::Edit && answer.level.permits(CollabAccess::Edit);
        let carry: Vec<Vec<u8>> = self.queue.drain(..).collect();
        self.said = if !carry.is_empty() && !may_carry {
            N::AccessChanged
        } else {
            N::Saved
        };
        let carry = if may_carry { carry } else { Vec::new() };
        if self.online {
            self.link = L::Live;
        } else {
            self.link = L::Offline;
        }
        out.push(E::Reset { carry });
        out.push(E::Announce(mode.presence()));
        if !self.live_open {
            self.live_open = true;
            out.push(E::OpenLive);
        }
    }

    fn forbidden(&mut self, out: &mut Vec<E>) {
        if !self.joining {
            return;
        }
        if let Some(next) = self.trying.fallback() {
            self.trying = next;
            out.push(E::Join(next));
            return;
        }
        self.joining = false;
        self.link = L::Unavailable;
        self.said = N::Unavailable;
        self.queue.clear();
        self.close_live(out);
    }

    fn join_failed(&mut self, now: u64, out: &mut Vec<E>) {
        if !self.joining {
            return;
        }
        self.joining = false;
        if !self.online {
            self.go_offline();
            return;
        }
        let attempt = match self.link {
            L::Reconnecting { attempt, .. } => attempt + 1,
            _ => 0,
        };
        self.wait_to_reconnect(now, attempt, out);
    }

    pub(super) fn wait_to_reconnect(&mut self, now: u64, attempt: u32, out: &mut Vec<E>) {
        let at = now + backoff(attempt);
        self.link = L::Reconnecting { attempt, at };
        self.said = N::Reconnecting;
        out.push(E::Wake(at));
    }

    const fn go_offline(&mut self) {
        self.link = L::Offline;
        self.said = N::Unsaved;
    }

    pub(super) fn close_live(&mut self, out: &mut Vec<E>) {
        if self.live_open {
            self.live_open = false;
            out.push(E::CloseLive);
        }
    }

    fn local(&mut self, now: u64, update: Vec<u8>, out: &mut Vec<E>) {
        let writable = self.joining || self.mode == Some(CollabMode::Edit);
        if self.ended() || !writable {
            return;
        }
        self.queue.push_back(update);
        self.schedule(now, FLUSH_MS, out);
    }

    pub(super) fn schedule(&mut self, now: u64, wait: u64, out: &mut Vec<E>) {
        if self.held_until.is_some() || self.joining || self.busy {
            return;
        }
        let at = now + wait;
        self.flush_at = Some(at);
        out.push(E::Wake(at));
    }

    pub(super) fn post(&mut self, out: &mut Vec<E>) {
        let ready = !self.busy
            && !self.joining
            && self.held_until.is_none()
            && matches!(self.link, L::Live)
            && self.mode == Some(CollabMode::Edit);
        let (Some(session), Some(update)) = (self.session.clone(), self.queue.front()) else {
            return;
        };
        if !ready {
            return;
        }
        self.busy = true;
        self.said = N::Saving;
        out.push(E::Push {
            session,
            update: update.clone(),
        });
    }

    fn pushed(&mut self, now: u64, seq: i64, missing: Option<Vec<u8>>, out: &mut Vec<E>) {
        if !self.busy {
            return;
        }
        self.busy = false;
        self.queue.pop_front();
        self.seq = self.seq.max(seq);
        if let Some(missing) = missing {
            out.push(E::Import(missing));
        }
        self.said = N::Saved;
        if !self.queue.is_empty() {
            self.schedule(now, FLUSH_MS, out);
        }
    }

    fn refused(&mut self, now: u64, why: CollabPushRefusal, out: &mut Vec<E>) {
        if !self.busy {
            return;
        }
        self.busy = false;
        match why {
            CollabPushRefusal::Contended { retry_after_ms } => {
                let wait = retry_after_ms.filter(|w| *w > 0).unwrap_or(RETRY_MS);
                let at = now + wait + self.jitter(wait);
                self.held_until = Some(at);
                self.said = N::Contended;
                out.push(E::Wake(at));
            },
            CollabPushRefusal::Rejoin => self.rejoin(true, N::Reconnecting, out),
            CollabPushRefusal::Rejected => self.rejoin(false, N::Refused, out),
            CollabPushRefusal::Revoked => self.revoke(out),
            CollabPushRefusal::Failed if !self.online => self.go_offline(),
            CollabPushRefusal::Failed => {
                self.said = N::Unsaved;
                self.schedule(now, RETRY_MS, out);
            },
        }
    }

    // Why: a refused change (`keep` false) is dropped, or it would be refused
    // again; anything typed while the join is in flight still carries.
    pub(super) fn rejoin(&mut self, keep: bool, said: N, out: &mut Vec<E>) {
        if !keep {
            self.queue.clear();
        }
        self.busy = false;
        self.said = said;
        self.join(out);
    }

    pub(super) fn revoke(&mut self, out: &mut Vec<E>) {
        self.link = L::Revoked;
        self.said = N::Revoked;
        self.queue.clear();
        self.busy = false;
        self.joining = false;
        self.held_until = None;
        self.flush_at = None;
        self.close_live(out);
    }

    fn live(&mut self, now: u64, signal: CollabLiveSignal, out: &mut Vec<E>) {
        if self.ended() {
            return;
        }
        match signal {
            CollabLiveSignal::Opened => {
                if self.said == N::Reconnecting && !self.joining {
                    self.said = N::Saved;
                }
            },
            CollabLiveSignal::Update {
                session,
                seq,
                update,
            } => self.remote(&session, seq, update, out),
            CollabLiveSignal::Resync => self.rejoin(true, N::CatchingUp, out),
            CollabLiveSignal::Revoked => self.revoke(out),
            CollabLiveSignal::Dropped => {
                self.live_open = false;
                if self.online {
                    self.wait_to_reconnect(now, 0, out);
                } else {
                    self.go_offline();
                }
            },
        }
    }
}
