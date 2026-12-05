//! The desktop's static key: kept sealed beside the harness's local state.
//!
//! The secret key is sealed by the device's [`Sealer`] (DPAPI, the login
//! keychain, the Secret Service or the kernel keyring) and only the sealed
//! bytes are written, to `desk.key` in the extension's state directory. A key
//! the sealer refuses for good is lost: a new one is made and every phone
//! pairs again. A sealer that cannot be used right now keeps the file as it
//! is and the desktop serves no phone.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::{Path, PathBuf};

use systemprompt::device::secure::{Sealer, SecureError};
use systemprompt::remote_protocol::keys::{KeyPair, SecretKey};

use super::error::RemoteDeskError;

const KEY_FILE: &str = "desk.key";

fn kept(path: &Path, source: std::io::Error) -> RemoteDeskError {
    RemoteDeskError::State {
        path: path.to_path_buf(),
        source,
    }
}

fn opened(sealer: &dyn Sealer, ciphertext: &[u8]) -> Result<Option<KeyPair>, RemoteDeskError> {
    match sealer.open(ciphertext) {
        Ok(opened_key) => {
            Ok(SecretKey::from_slice(&opened_key)
                .and_then(|secret| KeyPair::from_secret(secret).ok()))
        },
        Err(SecureError::Rejected { .. }) => {
            tracing::warn!(
                "the desktop key no longer opens; a new one is made and phones pair again"
            );
            Ok(None)
        },
        Err(error) => Err(RemoteDeskError::Insecure(error)),
    }
}

pub fn desk_key(dir: &Path, sealer: &dyn Sealer) -> Result<KeyPair, RemoteDeskError> {
    let path: PathBuf = dir.join(KEY_FILE);
    match std::fs::read(&path) {
        Ok(stored) => {
            if let Some(key) = opened(sealer, &stored)? {
                return Ok(key);
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
        Err(error) => return Err(kept(&path, error)),
    }
    if !sealer.available() {
        return Err(RemoteDeskError::Insecure(SecureError::Unsupported));
    }
    let key = KeyPair::generate()?;
    let kept_bytes = sealer
        .seal(key.secret.as_bytes())
        .map_err(RemoteDeskError::Insecure)?;
    std::fs::create_dir_all(dir).map_err(|error| kept(dir, error))?;
    std::fs::write(&path, kept_bytes).map_err(|error| kept(&path, error))?;
    Ok(key)
}
