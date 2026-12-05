//! The state remote control's handle, service and tunnel share.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use systemprompt::remote_protocol::RemoteProtocol;
use systemprompt::remote_protocol::keys::{KeyPair, PublicKey};
use systemprompt::remote_protocol::pairing::Pairing;
use systemprompt::remote_wire::PeerId;
use tokio::sync::watch;

use super::desk::DeskOps;
use super::history::{DeskConnection, DeskConnectionEnd};
use super::ledger::{DeskAuditEvent, PhoneLedger};
use super::lines::TunnelLines;
use super::peers::{PeerBook, PhoneLink};
use super::relay::RelayAccount;
use super::view::{DeskFailure, DeskStatus};

#[derive(Debug, Clone)]
pub(super) struct Attached {
    pub(super) ops: DeskOps,
    pub(super) key: KeyPair,
    pub(super) protocol: RemoteProtocol,
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn now_ms() -> u64 {
    chrono::Utc::now().timestamp_millis().max(0).unsigned_abs()
}

#[derive(Debug, Default)]
pub(super) struct DeskShared {
    pub(super) ledger: OnceLock<PhoneLedger>,
    pub(super) attached: Mutex<Option<Attached>>,
    pub(super) relay: Mutex<Option<Arc<dyn RelayAccount>>>,
    pub(super) shown: Mutex<Option<Pairing>>,
    pub(super) live: Mutex<Option<Arc<TunnelLines>>>,
    pub(super) book: PeerBook,
    pub(super) online: Mutex<HashSet<PeerId>>,
    pub(super) names: Mutex<HashMap<PeerId, String>>,
    pub(super) status: Mutex<(DeskStatus, Option<DeskFailure>)>,
    pub(super) changed: watch::Sender<u64>,
    pub(super) config: watch::Sender<u64>,
}

impl DeskShared {
    pub(super) fn touch(&self) {
        self.changed
            .send_modify(|count| *count = count.wrapping_add(1));
    }

    pub(super) fn reconfigure(&self) {
        self.config
            .send_modify(|count| *count = count.wrapping_add(1));
        self.touch();
    }

    pub(super) fn relay(&self) -> Option<Arc<dyn RelayAccount>> {
        lock(&self.relay).clone()
    }

    pub(super) fn attached(&self) -> Option<Attached> {
        lock(&self.attached).clone()
    }

    pub(super) fn set_status(&self, status: DeskStatus, failure: Option<DeskFailure>) {
        *lock(&self.status) = (status, failure);
        self.touch();
    }

    pub(super) fn set_live(&self, lines: Option<Arc<TunnelLines>>) {
        *lock(&self.live) = lines;
        if lock(&self.live).is_none() {
            lock(&self.online).clear();
        }
    }

    pub(super) fn live(&self) -> Option<Arc<TunnelLines>> {
        lock(&self.live).clone()
    }

    pub(super) fn shown(&self) -> Option<Pairing> {
        lock(&self.shown)
            .clone()
            .filter(|pairing| pairing.expires > now_ms())
    }

    pub(super) fn hide(&self) {
        *lock(&self.shown) = None;
        self.touch();
    }

    pub(super) fn audit(&self, label: String, event: DeskAuditEvent) {
        if let Some(ledger) = self.ledger.get()
            && let Err(error) = ledger.audit(label, event, now_ms().cast_signed())
        {
            tracing::warn!(%error, "the remote-control log could not be kept");
        }
        self.touch();
    }

    pub(super) fn presence(&self, phone: PeerId, online: bool) {
        if online {
            lock(&self.online).insert(phone);
        } else if lock(&self.online).remove(&phone) {
            let known = self.relay().and_then(|relay| {
                let ledger = self.ledger.get()?;
                ledger.phones(relay.account()).into_iter().find(|stored| {
                    stored
                        .public_key()
                        .is_some_and(|key| key.peer_id() == phone)
                })
            });
            if let Some(stored) = known {
                self.audit(stored.label(), DeskAuditEvent::Disconnected);
            }
        }
        self.touch();
    }

    pub(super) fn label(&self, key: &PublicKey) -> String {
        let id = key.peer_id();
        self.relay()
            .and_then(|relay| self.ledger.get()?.find(relay.account(), key))
            .and_then(|stored| stored.name)
            .or_else(|| lock(&self.names).get(&id).cloned())
            .unwrap_or_else(|| key.fingerprint())
    }

    // Why: closes a phone's session, telling it why, and logs the connection
    // when this call is what ended it.
    pub(super) fn end(
        &self,
        link: &PhoneLink,
        lines: Option<&TunnelLines>,
        end: DeskConnectionEnd,
    ) {
        let now = now_ms().cast_signed();
        let live = link.close(lines, end.reason(), now.unsigned_abs());
        let ended = if live { end } else { DeskConnectionEnd::Closed };
        let connection = DeskConnection {
            phone: link.key.peer_id(),
            name: self.label(&link.key),
            started_at: link.connected_at,
            ended_at: now,
            ended,
        };
        if let Some(ledger) = self.ledger.get()
            && let Err(error) = ledger.record_connection(connection)
        {
            tracing::warn!(%error, "a phone's connection could not be logged");
        }
        self.touch();
    }

    pub(super) fn ready(&self) -> Option<(Arc<dyn RelayAccount>, Attached)> {
        let enabled = self.ledger.get().is_some_and(PhoneLedger::enabled);
        enabled.then(|| self.relay().zip(self.attached())).flatten()
    }
}
