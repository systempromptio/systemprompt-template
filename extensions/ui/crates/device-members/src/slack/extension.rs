//! The `slack` extension: a handle over the reader's notifications and the
//! manifest applier that admits or withholds it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;
use std::sync::Arc;

use crate::notifications::{NotificationsExtension, NotificationsHandle};
use systemprompt::harness::contract::{DeviceContributions, ManifestAppliersSlot, SpExtension};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};

use crate::slack::handle::{Shared, SlackHandle};

/// Slack as an instance-side extension, depending on `notifications`.
///
/// It provides its [`SlackHandle`], which reads the notifications handle the
/// `notifications` member provided before it. Its applier admits the handle
/// while the applied instance enables `slack` and withholds it otherwise. It
/// contributes no service: it never calls Slack or the instance.
pub struct SlackExtension {
    shared: Arc<Shared>,
}

impl SlackExtension {
    pub const ID: ExtensionId = extension_id!("slack");

    pub fn handle(&self) -> SlackHandle {
        SlackHandle::new(Arc::clone(&self.shared))
    }
}

impl Default for SlackExtension {
    fn default() -> Self {
        Self {
            shared: Arc::new(Shared::new()),
        }
    }
}

impl fmt::Debug for SlackExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SlackExtension")
            .field("handle", &self.handle())
            .finish()
    }
}

impl SpExtension for SlackExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Slack").depends_on(NotificationsExtension::ID)
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let shared = Arc::clone(&self.shared);
        c.provide(move |r| {
            match r.get_arc::<NotificationsHandle>() {
                Ok(notifications) if !shared.is_attached() => {
                    shared.attach(NotificationsHandle::clone(&notifications));
                },
                Ok(_) => {},
                Err(error) => tracing::warn!(
                    extension = %Self::ID,
                    %error,
                    "no notifications handle was provided; slack stays withheld"
                ),
            }
            Ok(Arc::new(SlackHandle::new(shared)))
        });
        c.slot::<ManifestAppliersSlot>().add(Arc::new(Admission {
            shared: Arc::clone(&self.shared),
        }));
    }
}

struct Admission {
    shared: Arc<Shared>,
}

impl ManifestApplier for Admission {
    fn apply(&self, _instance: &AppliedInstance) -> Result<(), ApplyError> {
        self.shared.admit(true);
        Ok(())
    }

    fn clear(&self) {
        self.shared.admit(false);
    }
}
