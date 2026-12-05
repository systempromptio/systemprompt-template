//! [`RemoteDeskHandle`]: remote control as the desktop window and the relay
//! service reach it.
//!
//! The window reads [`RemoteDeskView`] and follows
//! [`RemoteDeskHandle::changes`]; it turns remote control on or off, shows a
//! pairing code, renames and revokes phones. The host attaches its engine and
//! sealer once ([`RemoteDeskHandle::attach_host`]); the applied instance's
//! relay follows sign-in.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::Path;
use std::sync::Arc;

use systemprompt::device::secure::Sealer;
use systemprompt::engine::run::Engine;
use systemprompt::remote_protocol::RemoteProtocol;
use systemprompt::remote_protocol::keys::PublicKey;
use systemprompt::remote_protocol::pairing::{Pairing, PairingRequest};
use systemprompt::remote_wire::PeerId;
use tokio::sync::watch;

use super::desk::DeskOps;
use super::error::RemoteDeskError;
use super::history::DeskConnectionEnd;
use super::identity::desk_key;
use super::ledger::{DeskAuditEvent, LedgerPhone, PhoneLedger};
use super::relay::{RelayAccount, RelayPeerKind};
use super::shared::{Attached, DeskShared, lock, now_ms};
use super::view::{DeskFailure, DeskPhone, DeskStatus, RemoteDeskView, ShownQr};

/// What the host hands remote control once.
///
/// Its engine, the device's sealer for the desktop key, the name phones see and
/// the remote-control protocol its phones speak.
#[derive(Clone)]
pub struct RemoteDeskHost {
    pub engine: Engine,
    pub sealer: Arc<dyn Sealer>,
    pub name: String,
    pub protocol: RemoteProtocol,
}

impl std::fmt::Debug for RemoteDeskHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteDeskHost")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Remote control on the desktop. Cheap to clone; every clone shares one
/// state.
#[derive(Debug, Clone, Default)]
pub struct RemoteDeskHandle {
    pub(super) shared: Arc<DeskShared>,
}

impl RemoteDeskHandle {
    pub fn attach_state(&self, dir: &Path) -> Result<(), RemoteDeskError> {
        if self.shared.ledger.get().is_none() {
            let ledger = PhoneLedger::open(dir)?;
            // Why: discard-ok: a second attach keeps the ledger the first one opened.
            let _kept = self.shared.ledger.set(ledger);
        }
        self.shared.reconfigure();
        Ok(())
    }

    pub fn attach_host(&self, dir: &Path, host: RemoteDeskHost) -> Result<(), RemoteDeskError> {
        let key = match desk_key(dir, host.sealer.as_ref()) {
            Ok(key) => key,
            Err(error) => {
                self.shared
                    .set_status(DeskStatus::Error, Some(DeskFailure::Insecure));
                return Err(error);
            },
        };
        if let Some(ledger) = self.shared.ledger.get() {
            ledger.note_desk_key(&key.public.fingerprint(), now_ms().cast_signed())?;
        }
        *lock(&self.shared.attached) = Some(Attached {
            ops: DeskOps {
                engine: host.engine,
                name: host.name,
            },
            key,
            protocol: host.protocol,
        });
        self.shared.reconfigure();
        Ok(())
    }

    pub fn follow(&self, relay: Arc<dyn RelayAccount>) {
        *lock(&self.shared.relay) = Some(relay);
        self.shared.hide();
        self.shared.reconfigure();
    }

    pub fn withhold(&self) {
        *lock(&self.shared.relay) = None;
        self.shared.hide();
        self.shared.reconfigure();
    }

    pub fn changes(&self) -> watch::Receiver<u64> {
        self.shared.changed.subscribe()
    }

    pub fn peer_id(&self) -> Option<PeerId> {
        self.shared
            .attached()
            .map(|attached| attached.key.public.peer_id())
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<(), RemoteDeskError> {
        let ledger = self.shared.ledger.get().ok_or(RemoteDeskError::Detached)?;
        ledger.set_enabled(enabled)?;
        if !enabled {
            self.shared.hide();
        }
        self.shared.reconfigure();
        Ok(())
    }

    pub async fn pair(&self) -> Result<ShownQr, RemoteDeskError> {
        let (relay, attached) = self.shared.ready().ok_or(RemoteDeskError::Off)?;
        let minted = relay.mint().await?;
        let now = now_ms();
        let pairing = Pairing::create(PairingRequest {
            instance: relay.instance().to_owned(),
            desktop_key: attached.key.public,
            now,
            ttl_ms: minted.expires_ms.saturating_sub(now),
            relay: Some(minted.token),
        })?;
        let shown = ShownQr {
            qr: pairing.encode(&attached.protocol),
            expires_ms: pairing.expires,
        };
        *lock(&self.shared.shown) = Some(pairing);
        self.shared.touch();
        Ok(shown)
    }

    pub fn cancel_pairing(&self) {
        self.shared.hide();
    }

    pub fn rename(&self, phone: &PeerId, name: &str) -> Result<bool, RemoteDeskError> {
        let (ledger, relay) = self.parts()?;
        let Some(stored) = paired_key(ledger, relay.as_ref(), phone) else {
            return Ok(false);
        };
        let renamed = ledger.rename(relay.account(), &stored, name)?;
        self.shared.touch();
        Ok(renamed)
    }

    pub async fn revoke(&self, phone: &PeerId) -> Result<(), RemoteDeskError> {
        let (ledger, relay) = self.parts()?;
        let key = paired_key(ledger, relay.as_ref(), phone).ok_or(RemoteDeskError::UnknownPhone)?;
        let removed = ledger.remove(relay.account(), &key)?;
        if let Some(link) = self.shared.book.remove(phone) {
            let lines = self.shared.live();
            self.shared
                .end(&link, lines.as_deref(), DeskConnectionEnd::Revoked);
        }
        lock(&self.shared.online).remove(phone);
        let label = removed.map_or_else(|| key.fingerprint(), |stored| stored.label());
        self.shared.audit(label, DeskAuditEvent::Revoked);
        let listed = relay.devices().await?;
        if let Some(device) = listed
            .iter()
            .find(|device| device.kind == RelayPeerKind::Phone && &device.peer_id == phone)
        {
            relay.revoke(device).await?;
        }
        Ok(())
    }

    fn parts(&self) -> Result<(&PhoneLedger, Arc<dyn RelayAccount>), RemoteDeskError> {
        let ledger = self.shared.ledger.get().ok_or(RemoteDeskError::Detached)?;
        let relay = self.shared.relay().ok_or(RemoteDeskError::NoInstance)?;
        Ok((ledger, relay))
    }

    pub fn view(&self) -> RemoteDeskView {
        let shared = &self.shared;
        let (status, failure) = *lock(&shared.status);
        let relay = shared.relay();
        let ledger = shared.ledger.get();
        let online = lock(&shared.online).clone();
        let names = lock(&shared.names).clone();
        let phones = match (ledger, &relay) {
            (Some(ledger), Some(relay)) => ledger
                .phones(relay.account())
                .into_iter()
                .filter_map(|stored| {
                    let key = stored.public_key()?;
                    let id = key.peer_id();
                    Some(DeskPhone {
                        id,
                        name: stored
                            .name
                            .clone()
                            .or_else(|| names.get(&id).cloned())
                            .unwrap_or_else(|| key.fingerprint()),
                        fingerprint: key.fingerprint(),
                        paired_at: stored.paired_at,
                        online: online.contains(&id),
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        RemoteDeskView {
            enabled: ledger.is_some_and(PhoneLedger::enabled),
            confirmed: ledger.is_some_and(PhoneLedger::confirmed),
            status,
            failure: failure.filter(|_| status == DeskStatus::Error),
            instance: relay.map(|relay| relay.instance().to_owned()),
            fingerprint: shared
                .attached()
                .map(|attached| attached.key.public.fingerprint()),
            pairing: shared
                .shown()
                .zip(shared.attached())
                .map(|(pairing, attached)| ShownQr {
                    qr: pairing.encode(&attached.protocol),
                    expires_ms: pairing.expires,
                }),
            phones,
            audit: ledger.map(PhoneLedger::log).unwrap_or_default(),
            driving: self.driving(),
            recent: ledger.map(PhoneLedger::recent).unwrap_or_default(),
            key_changed: ledger.and_then(PhoneLedger::key_change),
        }
    }
}

fn paired_key(ledger: &PhoneLedger, relay: &dyn RelayAccount, phone: &PeerId) -> Option<PublicKey> {
    ledger
        .phones(relay.account())
        .iter()
        .filter_map(LedgerPhone::public_key)
        .find(|key| &key.peer_id() == phone)
}
