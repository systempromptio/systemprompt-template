//! The extensions this window wires, in the order they register, and the
//! reads of what their assembly shares: each member's handle, the engine
//! halves and the manifest appliers the live sync hands an instance to.

use std::sync::Arc;

use systemprompt_device_members::brain::{BRAIN_EXTENSION, BrainExtension};
use systemprompt_device_members::drive::DriveExtension;
use systemprompt_device_members::notifications::NotificationsExtension;
use systemprompt_device_members::remote::RemoteDeskExtension;
use systemprompt_device_members::routines::RoutinesExtension;
use systemprompt_device_members::work::WorkExtension;
use systemprompt_engine::run::extension::ExtensionSet;
use systemprompt_harness::contract::{Dependencies, EngineExtensions, SpExtensionRegistration};
use systemprompt_harness::extension::{Enablement, ExtensionError, ManifestAppliers};
use systemprompt_harness::governance::GovernanceExtension;
use systemprompt_harness::members::SessionToolsExtension;
use systemprompt_plans_runner::PlansExtension;

use super::super::members::MembersExtension;
use super::super::start_error::StartError;

// Why: core's members in `core_members` order, then only the extensions this
// window wires end to end (N13); a headless command links the same set, so a
// run offers the tools the window does.
pub(crate) const WIRED: [SpExtensionRegistration; 10] = [
    SpExtensionRegistration::core::<GovernanceExtension>(GovernanceExtension::ID),
    SpExtensionRegistration::core::<SessionToolsExtension>(SessionToolsExtension::ID),
    SpExtensionRegistration::core::<NotificationsExtension>(NotificationsExtension::ID),
    SpExtensionRegistration::core::<BrainExtension>(BRAIN_EXTENSION),
    SpExtensionRegistration::core::<DriveExtension>(DriveExtension::ID),
    SpExtensionRegistration::core::<WorkExtension>(WorkExtension::ID),
    SpExtensionRegistration::core::<RoutinesExtension>(RoutinesExtension::ID),
    SpExtensionRegistration::core::<RemoteDeskExtension>(RemoteDeskExtension::ID),
    SpExtensionRegistration::of::<MembersExtension>(MembersExtension::ID),
    SpExtensionRegistration::of::<PlansExtension>(PlansExtension::ID),
];

pub(super) fn shared<T: Clone + Send + Sync + 'static>(
    resolved: &Dependencies,
    name: &'static str,
) -> Result<T, StartError> {
    resolved
        .get::<T>()
        .cloned()
        .map_err(|_missing| StartError::Unshared(name))
}

pub(super) fn engine_extensions(resolved: &Dependencies) -> Result<ExtensionSet, StartError> {
    resolved
        .find::<Arc<EngineExtensions>>()
        .map_or_else(
            || Ok(ExtensionSet::default()),
            |extensions| extensions.resolve(),
        )
        .map_err(|source| StartError::Extensions(ExtensionError::Resolve(source)))
}

pub(super) fn appliers(resolved: &Dependencies, enablement: &Enablement) -> Arc<ManifestAppliers> {
    resolved.find::<Arc<ManifestAppliers>>().map_or_else(
        || Arc::new(ManifestAppliers::new(Vec::new(), enablement.clone())),
        Arc::clone,
    )
}
