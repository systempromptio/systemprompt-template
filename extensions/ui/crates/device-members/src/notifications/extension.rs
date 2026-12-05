//! The `notifications` extension: one handle shared with the shell, the
//! manifest applier that points it at the applied instance or withholds it,
//! and the feed service.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use systemprompt::device::client::HttpClient;
use systemprompt::harness::contract::{
    BackgroundServicesSlot, DeviceContributions, ManifestAppliersSlot, SpExtension,
};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};

use crate::notifications::client::NotificationsClient;
use crate::notifications::handle::NotificationsHandle;
use crate::notifications::service::{NotificationsService, PollCadence};

/// The reader's notifications as an instance-side extension.
///
/// It provides its [`NotificationsHandle`]; its
/// applier follows the applied instance only while that instance enables
/// `notifications` and withholds the handle otherwise; its service polls the
/// feed with the default [`PollCadence`].
#[derive(Debug, Default)]
pub struct NotificationsExtension {
    handle: NotificationsHandle,
}

impl NotificationsExtension {
    pub const ID: ExtensionId = extension_id!("notifications");

    pub const fn handle(&self) -> &NotificationsHandle {
        &self.handle
    }
}

impl SpExtension for NotificationsExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Notifications")
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let http = c.ctx().http.clone();
        let provided = self.handle.clone();
        c.provide(move |_| Ok(Arc::new(provided)));
        c.slot::<ManifestAppliersSlot>()
            .add(Arc::new(FollowInstance {
                handle: self.handle.clone(),
                http,
            }));
        c.slot::<BackgroundServicesSlot>()
            .add(Arc::new(NotificationsService::new(
                self.handle.clone(),
                PollCadence::default(),
            )));
    }
}

struct FollowInstance {
    handle: NotificationsHandle,
    http: HttpClient,
}

impl ManifestApplier for FollowInstance {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        let client = NotificationsClient::new(
            &instance.client,
            self.http.clone(),
            Arc::clone(&instance.credentials),
        );
        self.handle.follow(instance.account.clone(), client);
        Ok(())
    }

    fn clear(&self) {
        self.handle.withhold();
    }
}
