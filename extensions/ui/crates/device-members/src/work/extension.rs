//! [`WorkExtension`]: the working pane's session bindings as one required
//! member.
//!
//! It provides the [`WorkBindings`] the Drive's tools read and adds one engine
//! extension: the "Working on" prompt section.

use std::sync::Arc;

use super::bindings::WorkBindings;
use super::engine::WorkEngine;
use systemprompt::harness::contract::{DeviceContributions, EngineExtensionsSlot, SpExtension};
use systemprompt::harness::extension::{ExtensionId, ExtensionMetadata, extension_id};

/// The working pane's session bindings as an instance-side extension.
#[derive(Debug, Default)]
pub struct WorkExtension {
    bindings: WorkBindings,
}

impl WorkExtension {
    pub const ID: ExtensionId = extension_id!("work");

    pub const fn bindings(&self) -> &WorkBindings {
        &self.bindings
    }

    pub(crate) const fn describe() -> ExtensionMetadata {
        ExtensionMetadata::new(Self::ID, "Work").mark_required()
    }
}

impl SpExtension for WorkExtension {
    fn metadata(&self) -> ExtensionMetadata {
        Self::describe()
    }

    fn contribute(&self, c: &mut DeviceContributions<'_>) {
        let provided = self.bindings.clone();
        c.provide(move |_| Ok(Arc::new(provided)));
        c.slot::<EngineExtensionsSlot>()
            .add(Arc::new(WorkEngine::new(self.bindings.clone())));
    }
}
