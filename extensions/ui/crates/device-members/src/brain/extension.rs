//! [`BrainExtension`]: the brain's instance-side half, named in the
//! registration list of [`systemprompt::harness::extension`].
//!
//! `contribute` provides the [`BrainService`], where the shell half finds it;
//! the engine half, the applier and the probe are built over that one service.
//! The applier attaches the applied instance's client while the instance admits
//! the extension and detaches it otherwise, so a brain the instance did not
//! enable for this host is never reached.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use systemprompt::harness::contract::{
    BackgroundServicesSlot, DeviceContributions, EngineExtensionsSlot, ManifestAppliersSlot,
    SpExtension,
};
use systemprompt::harness::extension::{
    AppliedInstance, ApplyError, ExtensionId, ExtensionMetadata, ManifestApplier, extension_id,
};

use crate::brain::client::BrainClient;
use crate::brain::engine::BrainEngine;
use crate::brain::service::{BrainProbe, BrainService};

pub const BRAIN_EXTENSION: ExtensionId = extension_id!("brain");

const NAME: &str = "Brain";

pub(crate) const fn metadata() -> ExtensionMetadata {
    ExtensionMetadata::new(BRAIN_EXTENSION, NAME)
}

/// The brain extension: team memory over the instance's brain API.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrainExtension;

impl SpExtension for BrainExtension {
    fn metadata(&self) -> ExtensionMetadata {
        metadata()
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let ctx = c.ctx();
        let service = BrainService::new(ctx.http.clone());
        let settings = ctx.settings_for(&BRAIN_EXTENSION);
        let provided = service.clone();
        c.provide(move |_| Ok(Arc::new(provided)));
        c.slot::<EngineExtensionsSlot>()
            .add(Arc::new(BrainEngine::new(service.clone(), settings)));
        c.slot::<ManifestAppliersSlot>().add(Arc::new(BrainApplier {
            service: service.clone(),
        }));
        c.slot::<BackgroundServicesSlot>()
            .add(Arc::new(BrainProbe::new(service)));
    }
}

struct BrainApplier {
    service: BrainService,
}

impl ManifestApplier for BrainApplier {
    fn apply(&self, instance: &AppliedInstance) -> Result<(), ApplyError> {
        let client = BrainClient::new(
            &instance.client,
            self.service.http().clone(),
            Arc::clone(&instance.credentials),
        );
        self.service.attach(client);
        Ok(())
    }

    fn clear(&self) {
        self.service.detach();
    }
}
