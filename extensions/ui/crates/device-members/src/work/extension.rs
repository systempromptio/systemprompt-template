//! [`WorkExtension`]: the working pane's session bindings and the engine's
//! session tools as one required member.
//!
//! It provides the [`WorkBindings`] the Drive's tools read and adds four
//! engine extensions: the "Working on" prompt section, and the todo, artifact
//! and question tools, whose todos and artifacts are kept in the engine's
//! session store (the [`Store`] the composition root seeds).
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use systemprompt::engine::run::{self, StoreArtifacts, StoreTodos};
use systemprompt::engine::store::Store;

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
        c.requires::<Store>();
        c.slot::<EngineExtensionsSlot>()
            .add(Arc::new(WorkEngine::new(self.bindings.clone())))
            .add_with(|r| {
                let store = r.get::<Store>()?;
                Ok(run::todo::extension(Arc::new(StoreTodos::new(store))))
            })
            .add_with(|r| {
                let store = r.get::<Store>()?;
                Ok(run::artifact::extension(Arc::new(StoreArtifacts::new(
                    store,
                ))))
            })
            .add(run::question::extension());
    }
}
