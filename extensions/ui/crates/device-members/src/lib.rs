//! The members of the device composition that ship with it.
//!
//! Drive, Brain, notifications and Slack are each the instance-side half of
//! one extension; work binds each chat session to the subject open in the
//! working pane and offers the engine's todo, artifact and question tools.
//! [`core_members`] names them and the governance extension as core's own,
//! and [`SpExtensions::registered`] builds the composition from that list; a
//! composer appends its own registrations to it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub mod brain;
pub mod drive;
pub mod notifications;
pub mod remote;
pub mod routines;
pub mod slack;
pub mod work;

mod task_set;

use crate::contract::{SpExtensionRegistration, SpExtensions};
use crate::extension::ExtensionError;
use crate::governance::GovernanceExtension;
use crate::members::brain::{BRAIN_EXTENSION, BrainExtension};
use crate::members::drive::DriveExtension;
use crate::members::notifications::NotificationsExtension;
use crate::members::remote::RemoteDeskExtension;
use crate::members::routines::RoutinesExtension;
use crate::members::slack::SlackExtension;
use crate::members::work::WorkExtension;

#[must_use]
pub fn core_members() -> Vec<SpExtensionRegistration> {
    vec![
        SpExtensionRegistration::core::<GovernanceExtension>(GovernanceExtension::ID),
        SpExtensionRegistration::core::<DriveExtension>(DriveExtension::ID),
        SpExtensionRegistration::core::<BrainExtension>(BRAIN_EXTENSION),
        SpExtensionRegistration::core::<NotificationsExtension>(NotificationsExtension::ID),
        SpExtensionRegistration::core::<SlackExtension>(SlackExtension::ID),
        SpExtensionRegistration::core::<WorkExtension>(WorkExtension::ID),
        SpExtensionRegistration::core::<RoutinesExtension>(RoutinesExtension::ID),
        SpExtensionRegistration::core::<RemoteDeskExtension>(RemoteDeskExtension::ID),
    ]
}

impl SpExtensions {
    pub fn registered() -> Result<Self, ExtensionError> {
        Self::from_registrations(&core_members())
    }
}
