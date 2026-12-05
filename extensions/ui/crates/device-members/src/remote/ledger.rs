//! What the desktop keeps of remote control: the toggle, the paired phones,
//! the pairing tokens already used and the connection log.
//!
//! Only public keys and SHA-256 hashes are kept, never a secret. A phone is
//! paired on one account. A used token stays until its pairing has expired,
//! so a token is single use across restarts. The log keeps 50 entries, newest
//! first, and counts the same event of the same phone again in one entry.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use systemprompt::identifiers::AccountId;
use systemprompt::remote_protocol::bytes::{from_base64url, to_base64url};
use systemprompt::remote_protocol::keys::{PublicKey, sha256};
use systemprompt::remote_protocol::pairing::PairingToken;
use systemprompt::remote_wire::bytes::to_hex;

use super::error::RemoteDeskError;

const LEDGER_FILE: &str = "remote.json";
pub const AUDIT_LENGTH: usize = 50;

/// A phone paired on one account; only its public key is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerPhone {
    pub account: AccountId,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub paired_at: i64,
}

impl LedgerPhone {
    pub fn public_key(&self) -> Option<PublicKey> {
        from_base64url(&self.key).and_then(|bytes| PublicKey::from_slice(&bytes))
    }

    pub fn label(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            self.public_key()
                .map_or_else(String::new, |key| key.fingerprint())
        })
    }
}

/// What happened to a phone, as the connection log names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeskAuditEvent {
    Paired,
    Connected,
    Disconnected,
    Revoked,
    Refused,
}

/// One entry of the connection log; `count` events from `since` to `at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeskAudit {
    pub at: i64,
    pub count: u32,
    pub since: i64,
    pub phone: String,
    pub event: DeskAuditEvent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct UsedToken {
    hash: String,
    expires: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct LedgerFile {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    confirmed: bool,
    #[serde(default)]
    phones: Vec<LedgerPhone>,
    #[serde(default)]
    tokens: Vec<UsedToken>,
    #[serde(default)]
    pub(super) audit: Vec<DeskAudit>,
    #[serde(default)]
    pub(super) key: super::history::DeskKeyRecord,
    #[serde(default)]
    pub(super) recent: Vec<super::history::DeskConnection>,
}

/// The remote-control ledger, written through on every change.
#[derive(Debug)]
pub struct PhoneLedger {
    path: PathBuf,
    file: Mutex<LedgerFile>,
}

fn token_hash(token: &PairingToken) -> String {
    to_hex(&sha256(token.as_bytes()))
}

impl PhoneLedger {
    pub fn open(dir: &Path) -> Result<Self, RemoteDeskError> {
        let path = dir.join(LEDGER_FILE);
        let file = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => LedgerFile::default(),
            Err(source) => return Err(RemoteDeskError::State { path, source }),
        };
        Ok(Self {
            path,
            file: Mutex::new(file),
        })
    }

    pub(super) fn change<T>(
        &self,
        apply: impl FnOnce(&mut LedgerFile) -> T,
    ) -> Result<T, RemoteDeskError> {
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = file.clone();
        let value = apply(&mut next);
        if next != *file {
            let bytes = serde_json::to_vec_pretty(&next)?;
            let state = |source| RemoteDeskError::State {
                path: self.path.clone(),
                source,
            };
            if let Some(dir) = self.path.parent() {
                std::fs::create_dir_all(dir).map_err(state)?;
            }
            let staged = self.path.with_extension("json.new");
            std::fs::write(&staged, bytes).map_err(state)?;
            std::fs::rename(&staged, &self.path).map_err(state)?;
            *file = next;
        }
        drop(file);
        Ok(value)
    }

    pub(super) fn read<T>(&self, look: impl FnOnce(&LedgerFile) -> T) -> T {
        look(&self.file.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn enabled(&self) -> bool {
        self.read(|file| file.enabled)
    }

    pub fn confirmed(&self) -> bool {
        self.read(|file| file.confirmed)
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<(), RemoteDeskError> {
        self.change(|file| {
            file.enabled = enabled;
            file.confirmed |= enabled;
        })
    }

    pub fn phones(&self, account: &AccountId) -> Vec<LedgerPhone> {
        self.read(|file| {
            file.phones
                .iter()
                .filter(|phone| &phone.account == account)
                .cloned()
                .collect()
        })
    }

    pub fn knows(&self, account: &AccountId, key: &PublicKey) -> bool {
        let encoded = to_base64url(key.as_bytes());
        self.read(|file| {
            file.phones
                .iter()
                .any(|phone| &phone.account == account && phone.key == encoded)
        })
    }

    pub fn find(&self, account: &AccountId, key: &PublicKey) -> Option<LedgerPhone> {
        let encoded = to_base64url(key.as_bytes());
        self.read(|file| {
            file.phones
                .iter()
                .find(|phone| &phone.account == account && phone.key == encoded)
                .cloned()
        })
    }

    pub fn add(
        &self,
        account: &AccountId,
        key: &PublicKey,
        now: i64,
    ) -> Result<(), RemoteDeskError> {
        let encoded = to_base64url(key.as_bytes());
        self.change(|file| {
            if !file
                .phones
                .iter()
                .any(|phone| &phone.account == account && phone.key == encoded)
            {
                file.phones.push(LedgerPhone {
                    account: account.clone(),
                    key: encoded,
                    name: None,
                    paired_at: now,
                });
            }
        })
    }

    pub fn rename(
        &self,
        account: &AccountId,
        key: &PublicKey,
        name: &str,
    ) -> Result<bool, RemoteDeskError> {
        let encoded = to_base64url(key.as_bytes());
        let name = name.trim();
        self.change(|file| {
            file.phones
                .iter_mut()
                .find(|phone| &phone.account == account && phone.key == encoded)
                .map(|phone| phone.name = (!name.is_empty()).then(|| name.to_owned()))
                .is_some()
        })
    }

    pub fn remove(
        &self,
        account: &AccountId,
        key: &PublicKey,
    ) -> Result<Option<LedgerPhone>, RemoteDeskError> {
        let encoded = to_base64url(key.as_bytes());
        self.change(|file| {
            let at = file
                .phones
                .iter()
                .position(|phone| &phone.account == account && phone.key == encoded)?;
            Some(file.phones.remove(at))
        })
    }

    pub fn used(&self, token: &PairingToken, now: u64) -> bool {
        let hash = token_hash(token);
        self.read(|file| {
            file.tokens
                .iter()
                .any(|used| used.expires > now && used.hash == hash)
        })
    }

    pub fn claim(
        &self,
        token: &PairingToken,
        expires: u64,
        now: u64,
    ) -> Result<bool, RemoteDeskError> {
        let hash = token_hash(token);
        self.change(|file| {
            file.tokens.retain(|used| used.expires > now);
            if file.tokens.iter().any(|used| used.hash == hash) {
                return false;
            }
            file.tokens.push(UsedToken { hash, expires });
            true
        })
    }
}
