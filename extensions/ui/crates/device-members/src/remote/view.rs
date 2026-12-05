//! What the desktop window shows of remote control.
//!
//! No key, credential or pairing secret but the QR text a window shows.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::{Deserialize, Serialize};
use systemprompt::engine::store::SessionId;
use systemprompt::remote_wire::PeerId;

use super::history::{DeskConnection, DeskKeyChange};
use super::ledger::DeskAudit;

/// Where the desktop's relay connection stands.
///
/// `Off` (the toggle is off), `Idle` (on, but no signed-in instance or no
/// engine yet), `Connecting`, `Connected` and `Error` with its [`DeskFailure`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskStatus {
    #[default]
    Off,
    Idle,
    Connecting,
    Connected,
    Error,
}

/// Why the relay connection failed: the desktop key cannot be kept, the
/// relay does not answer, or the instance refused the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskFailure {
    Insecure,
    Offline,
    Refused,
}

/// The pairing code a window shows, and when it stops working.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownQr {
    pub qr: String,
    pub expires_ms: u64,
}

/// A phone paired with this desktop on the active instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskPhone {
    pub id: PeerId,
    pub name: String,
    pub fingerprint: String,
    pub paired_at: i64,
    pub online: bool,
}

/// Remote control as the desktop window reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteDeskView {
    pub enabled: bool,
    pub confirmed: bool,
    pub status: DeskStatus,
    pub failure: Option<DeskFailure>,
    pub instance: Option<String>,
    pub fingerprint: Option<String>,
    pub pairing: Option<ShownQr>,
    pub phones: Vec<DeskPhone>,
    pub audit: Vec<DeskAudit>,
    #[serde(default)]
    pub driving: Vec<DeskDrive>,
    #[serde(default)]
    pub recent: Vec<DeskConnection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_changed: Option<DeskKeyChange>,
}

/// Where a driven session's turn stands on this desktop's engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DeskTurn {
    #[default]
    Idle,
    Running,
    Retrying {
        attempt: u32,
    },
}

/// A session a phone drives now: which phone, since when, and its turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskDrive {
    pub session_id: SessionId,
    pub phone: PeerId,
    pub phone_name: String,
    pub since: i64,
    pub turn: DeskTurn,
}
