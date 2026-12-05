//! The seam to the instance's relay: minting a pairing, the person's devices,
//! revoking one, and the desktop's socket.
//!
//! [`RelayAccount`] is held as `dyn`, so it uses `async_trait`: the tunnel
//! follows whichever account is applied, and tests hand it an in-memory relay.
//! A [`RelaySocket`] is two channels: binary messages out, and binary messages
//! or the close code in.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt::Debug;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_remote_wire::PeerId;
use systemprompt_traits::OwnedTask;
use tokio::sync::mpsc;

use super::error::RemoteDeskError;

/// What the relay socket delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayFrame {
    Message(Vec<u8>),
    Closed(u16),
}

/// An open relay socket: what to send, what arrives, and the task pumping
/// it, aborted when the socket is dropped.
#[derive(Debug)]
pub struct RelaySocket {
    pub outbound: mpsc::UnboundedSender<Vec<u8>>,
    pub inbound: mpsc::Receiver<RelayFrame>,
    pub pump: Option<OwnedTask<()>>,
}

/// A pairing token the relay minted, and when it stops working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MintedPairing {
    pub token: String,
    pub expires_ms: u64,
}

/// Which end of a tunnel a relay device is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RelayPeerKind {
    Desktop,
    Phone,
}

/// One live device of the person, as the relay lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayDeviceRow {
    pub id: String,
    pub kind: RelayPeerKind,
    pub peer_id: PeerId,
    pub name: String,
    pub online: bool,
}

/// The applied account's relay, as the desktop reaches it.
///
/// Held as `dyn` (the tunnel follows whichever account is applied, and tests
/// pass an in-memory relay), which is why it uses `async_trait`.
#[async_trait]
pub trait RelayAccount: Send + Sync + Debug {
    fn account(&self) -> &AccountId;

    fn instance(&self) -> &str;

    async fn mint(&self) -> Result<MintedPairing, RemoteDeskError>;

    async fn devices(&self) -> Result<Vec<RelayDeviceRow>, RemoteDeskError>;

    async fn revoke(&self, device: &RelayDeviceRow) -> Result<(), RemoteDeskError>;

    async fn dial(&self, peer: PeerId) -> Result<RelaySocket, RemoteDeskError>;
}
