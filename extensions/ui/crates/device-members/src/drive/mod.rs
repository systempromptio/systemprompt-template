//! The `drive` extension.
//!
//! The handle shared with the shell, the manifest applier that points it at
//! the applied instance or withholds it, the agent tools of its engine half
//! and the service that keeps the local folder sync on the applied account.
//!
//! An instance that does not enable `drive` for this host, or no applied
//! instance at all, leaves the handle withheld: no client, no tools offered,
//! the sync stopped.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub mod agent;
mod engine;
mod follow;
mod handle;
mod kind;
mod ops;
mod settings;
mod tools;

use std::path::PathBuf;
use std::sync::Arc;

use crate::work::WorkBindings;
use systemprompt::device::client::HttpClient;
use systemprompt::harness::contract::{
    BackgroundServicesSlot, DeviceContributions, EngineExtensionsSlot, ManifestAppliersSlot,
    SpExtension,
};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, EngineExtension, ExtensionId, ExtensionMetadata, ManifestApplier,
    SpContext, extension_id,
};

pub use engine::DriveEngine;
pub use follow::DriveFollower;
pub use handle::{DriveHandle, DriveWithheld};
pub use kind::DocumentKind;
pub use ops::ProposeOp;
pub use settings::DriveSettings;
pub use tools::{PERMISSION, TOOL_NAMES};

use systemprompt::drive::client::DriveClient;
use systemprompt::drive::sync::default_drive_root;

/// The Drive as an instance-side extension.
///
/// It provides its [`DriveHandle`]; its applier
/// follows the applied instance while that instance enables `drive` and
/// withholds the handle otherwise; its engine half offers the Drive tools,
/// completed from the [`WorkBindings`] the work extension provides; its
/// [`DriveFollower`] service keeps the local folder sync on the applied
/// account, in the folder named by [`DriveSettings`].
#[derive(Debug, Default)]
pub struct DriveExtension {
    handle: DriveHandle,
}

impl DriveExtension {
    pub const ID: ExtensionId = extension_id!("drive");

    pub const fn handle(&self) -> &DriveHandle {
        &self.handle
    }

    pub fn default_folder(ctx: &SpContext) -> Option<PathBuf> {
        ctx.paths
            .documents
            .as_deref()
            .map(|documents| default_drive_root(documents, ctx.info.product))
    }

    pub(crate) const fn describe() -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Drive")
    }
}

impl SpExtension for DriveExtension {
    fn metadata(&self) -> ExtensionMetadata {
        Self::describe()
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let ctx = c.ctx();
        let provided = self.handle.clone();
        c.provide(move |_| Ok(Arc::new(provided)));
        let handle = self.handle.clone();
        c.slot::<EngineExtensionsSlot>().add_with(move |r| {
            let work = r.get_arc::<WorkBindings>().map_or_else(
                |_| WorkBindings::default(),
                |work| WorkBindings::clone(&work),
            );
            let engine: Arc<dyn EngineExtension> = Arc::new(DriveEngine::new(handle, work));
            Ok(engine)
        });
        c.slot::<ManifestAppliersSlot>()
            .add(Arc::new(FollowInstance {
                handle: self.handle.clone(),
                http: ctx.http.clone(),
            }));
        c.slot::<BackgroundServicesSlot>()
            .add(Arc::new(DriveFollower::new(
                self.handle.clone(),
                ctx.accounts.clone(),
                ctx.http.clone(),
                ctx.settings_for(&Self::ID),
                Self::default_folder(ctx),
            )));
    }
}

struct FollowInstance {
    handle: DriveHandle,
    http: HttpClient,
}

impl ManifestApplier for FollowInstance {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        let client = DriveClient::new(
            &instance.client,
            self.http.clone(),
            Arc::clone(&instance.credentials),
        );
        self.handle
            .follow(instance.account.clone(), instance.client.clone(), client);
        Ok(())
    }

    fn clear(&self) {
        self.handle.withhold();
    }
}
