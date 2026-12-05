//! The `remote` extension: this desktop as the end paired phones control.
//!
//! The desktop keeps a static key sealed beside its local state
//! ([`identity`]), shows a pairing code minted on the applied instance's
//! relay, and keeps the phones it paired, the used pairing tokens and a
//! connection log ([`ledger`]). While remote control is on,
//! [`RemoteDeskService`] holds one socket to the relay's desktop endpoint and
//! answers every phone's Noise channel; a paired phone lists the
//! sessions, reads and follows transcripts, prompts, answers questions,
//! decides permissions and stops runs on the engine the window drives, and
//! nothing else ([`access`], [`desk`]). [`RemoteDeskHandle`] is what the
//! member provides to the window.
//!
//! This is not [`systemprompt::harness::device_sessions`]: that publishes a
//! host's sessions to the instance for the web, and applies the owner's
//! controls from the instance's queue. Here the phone reaches the desktop
//! itself, end to end encrypted through the relay; both drive the same engine
//! calls.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub mod access;
pub mod desk;
pub mod error;
pub mod follow;
pub mod handle;
pub mod history;
pub mod http_relay;
pub mod identity;
pub mod ledger;
mod lines;
mod peers;
mod policy;
pub mod relay;
mod reply;
mod serve;
pub mod service;
mod shared;
mod sharing;
mod tunnel;
pub mod turns;
pub mod view;
pub mod wire;

use std::sync::Arc;

use systemprompt::harness::contract::{
    BackgroundServicesSlot, DeviceContributions, ManifestAppliersSlot, SpExtension,
};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};

pub use error::RemoteDeskError;
pub use handle::{RemoteDeskHandle, RemoteDeskHost};
pub use history::{DeskConnection, DeskConnectionEnd, DeskKeyChange};
pub use http_relay::InstanceRelay;
pub use relay::{
    MintedPairing, RelayAccount, RelayDeviceRow, RelayFrame, RelayPeerKind, RelaySocket,
};
pub use service::RemoteDeskService;
pub use view::{DeskDrive, DeskFailure, DeskPhone, DeskStatus, DeskTurn, RemoteDeskView, ShownQr};

/// Remote control from paired phones, as a member of the device composition.
#[derive(Debug, Default)]
pub struct RemoteDeskExtension {
    handle: RemoteDeskHandle,
}

impl RemoteDeskExtension {
    pub const ID: ExtensionId = extension_id!("remote");

    pub const fn handle(&self) -> &RemoteDeskHandle {
        &self.handle
    }
}

impl SpExtension for RemoteDeskExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Remote control")
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let ctx = c.ctx();
        let state = ctx.paths.extension_state(&Self::ID);
        let provided = self.handle.clone();
        c.provide(move |_| {
            if let Err(error) = provided.attach_state(&state) {
                tracing::warn!(%error, "the remote-control state could not be read; remote control stays off");
            }
            Ok(Arc::new(provided))
        });
        c.slot::<ManifestAppliersSlot>().add(Arc::new(FollowRelay {
            handle: self.handle.clone(),
            http: ctx.http.reqwest().clone(),
        }));
        c.slot::<BackgroundServicesSlot>()
            .add(Arc::new(RemoteDeskService::new(self.handle.clone())));
    }
}

struct FollowRelay {
    handle: RemoteDeskHandle,
    http: reqwest::Client,
}

impl ManifestApplier for FollowRelay {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        self.handle.follow(Arc::new(InstanceRelay::new(
            instance.account.clone(),
            &instance.applied.instance_url,
            self.http.clone(),
            Arc::clone(&instance.credentials),
        )));
        Ok(())
    }

    fn clear(&self) {
        self.handle.withhold();
    }
}
