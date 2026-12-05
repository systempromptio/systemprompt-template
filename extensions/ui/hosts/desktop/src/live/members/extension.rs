//! The host-side extension that follows the signed-in instance for the
//! business destinations, and the handle the window's effects read it from.
//!
//! It is `required`, so its applier takes every applied instance: core's
//! manifest names the harness extensions it admits, and the install members
//! these destinations call (page-editor, seo, crm, crm-google, messaging)
//! are not among them. Whether a member is served is learnt from its routes.

use std::sync::{Arc, RwLock};

use systemprompt_device::client::HttpClient;
use systemprompt_harness::contract::{DeviceContributions, ManifestAppliersSlot, SpExtension};
use systemprompt_harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};
use url::Url;

use super::client::MembersClient;

/// The client for the instance the window is signed in to, if any.
#[derive(Debug, Clone, Default)]
pub struct MembersHandle {
    held: Arc<RwLock<Option<MembersClient>>>,
}

impl MembersHandle {
    #[must_use]
    pub fn client(&self) -> Option<MembersClient> {
        self.held.read().ok().and_then(|held| held.clone())
    }

    pub fn follow(&self, client: MembersClient) {
        if let Ok(mut held) = self.held.write() {
            *held = Some(client);
        }
    }

    pub fn withhold(&self) {
        if let Ok(mut held) = self.held.write() {
            *held = None;
        }
    }
}

/// The business destinations' instance-side half.
#[derive(Debug, Default)]
pub struct MembersExtension {
    handle: MembersHandle,
}

impl MembersExtension {
    pub const ID: ExtensionId = extension_id!("site-members");
}

impl SpExtension for MembersExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata {
            required: true,
            ..ExtensionMetadata::new(Self::ID, "Site members")
        }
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
    }
}

struct FollowInstance {
    handle: MembersHandle,
    http: HttpClient,
}

#[derive(Debug, thiserror::Error)]
#[error("the instance address is not a URL")]
struct BadBase(#[source] url::ParseError);

impl ManifestApplier for FollowInstance {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        let base = Url::parse(instance.client.base()).map_err(|e| ApplyError::new(BadBase(e)))?;
        self.handle.follow(MembersClient::new(
            base,
            self.http.clone(),
            Arc::clone(&instance.credentials),
        ));
        Ok(())
    }

    fn clear(&self) {
        self.handle.withhold();
    }
}
