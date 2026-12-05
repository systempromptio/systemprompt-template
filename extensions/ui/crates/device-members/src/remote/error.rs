//! Why a remote-control call on the desktop did not go through.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::PathBuf;

use systemprompt::device::secure::SecureError;
use systemprompt::remote_protocol::RemoteError;

/// A remote-control failure on the desktop.
#[derive(Debug, thiserror::Error)]
pub enum RemoteDeskError {
    #[error("remote control is off")]
    Off,
    #[error("no signed-in instance carries remote control")]
    NoInstance,
    #[error("the desktop is not attached to its engine yet")]
    Detached,
    #[error("no phone with that id is paired")]
    UnknownPhone,
    #[error("the desktop key cannot be kept on this machine")]
    Insecure(#[source] SecureError),
    #[error("the remote-control state at {path} could not be kept")]
    State {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("the remote-control state could not be encoded")]
    Encode(#[from] serde_json::Error),
    #[error("the relay could not be reached")]
    Network(#[source] reqwest::Error),
    #[error("the relay socket did not open")]
    Socket(#[source] Box<tokio_tungstenite::tungstenite::Error>),
    #[error("the relay answered {status}")]
    Relay { status: u16 },
    #[error("the account has no session token for the relay")]
    Credentials,
    #[error(transparent)]
    Protocol(#[from] RemoteError),
}
