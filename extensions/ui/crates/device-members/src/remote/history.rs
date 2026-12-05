//! What the remote-control ledger keeps beyond the phones: the connection
//! log, the desktop key's fingerprint with a changed-key warning, and the
//! recent connections.
//!
//! The warning is set when the desktop key the host attaches is not the one
//! the ledger last saw, and stays across restarts until acknowledged. The
//! recent connections keep who connected, when, and how it ended, newest
//! first, at most [`RECENT_LENGTH`].
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::{Deserialize, Serialize};
use systemprompt::remote_wire::PeerId;

use super::error::RemoteDeskError;
use super::ledger::{AUDIT_LENGTH, DeskAudit, DeskAuditEvent, PhoneLedger};

pub const RECENT_LENGTH: usize = 20;

/// The desktop key changed: every paired phone has to pair again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskKeyChange {
    pub previous: String,
    pub current: String,
    pub at: i64,
}

/// The desktop key the ledger last saw, and an unacknowledged change of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskKeyRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<DeskKeyChange>,
}

/// How a phone's connection ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskConnectionEnd {
    Replaced,
    Revoked,
    Expired,
    Stopped,
    Closed,
}

impl DeskConnectionEnd {
    pub(super) const fn reason(self) -> &'static str {
        match self {
            Self::Replaced => "replaced",
            Self::Revoked => "revoked",
            Self::Expired => "expired",
            Self::Stopped => "stopped",
            Self::Closed => "closed",
        }
    }
}

/// One past connection of a phone: who, from when to when, how it ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskConnection {
    pub phone: PeerId,
    pub name: String,
    pub started_at: i64,
    pub ended_at: i64,
    pub ended: DeskConnectionEnd,
}

impl PhoneLedger {
    pub fn note_desk_key(
        &self,
        fingerprint: &str,
        at: i64,
    ) -> Result<Option<DeskKeyChange>, RemoteDeskError> {
        self.change(|file| {
            let key = &mut file.key;
            if let Some(previous) = key.fingerprint.as_deref()
                && previous != fingerprint
            {
                key.changed = Some(DeskKeyChange {
                    previous: previous.to_owned(),
                    current: fingerprint.to_owned(),
                    at,
                });
            }
            key.fingerprint = Some(fingerprint.to_owned());
            key.changed.clone()
        })
    }

    pub fn key_change(&self) -> Option<DeskKeyChange> {
        self.read(|file| file.key.changed.clone())
    }

    pub fn acknowledge_key_change(&self) -> Result<bool, RemoteDeskError> {
        self.change(|file| file.key.changed.take().is_some())
    }

    pub fn record_connection(&self, connection: DeskConnection) -> Result<(), RemoteDeskError> {
        self.change(|file| {
            file.recent.insert(0, connection);
            file.recent.truncate(RECENT_LENGTH);
        })
    }

    pub fn recent(&self) -> Vec<DeskConnection> {
        self.read(|file| file.recent.clone())
    }

    pub fn audit(
        &self,
        phone: String,
        event: DeskAuditEvent,
        at: i64,
    ) -> Result<(), RemoteDeskError> {
        self.change(|file| {
            match file.audit.first_mut() {
                Some(last) if last.phone == phone && last.event == event => {
                    last.at = at;
                    last.count = last.count.saturating_add(1);
                },
                _ => file.audit.insert(
                    0,
                    DeskAudit {
                        at,
                        count: 1,
                        since: at,
                        phone,
                        event,
                    },
                ),
            }
            file.audit.truncate(AUDIT_LENGTH);
        })
    }

    pub fn log(&self) -> Vec<DeskAudit> {
        self.read(|file| file.audit.clone())
    }
}
