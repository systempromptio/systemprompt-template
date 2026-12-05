//! The product members of the device composition: Drive, Brain,
//! notifications, Slack, work, routines and remote.
//!
//! Drive, Brain, notifications and Slack are each the instance-side half of
//! one extension; work binds each chat session to the subject open in the
//! working pane and offers the engine's todo, artifact and question tools.
//! [`members`] names them in registration order; a host appends them to
//! core's own members (`systemprompt::harness::members::core_members`)
//! before it builds the composition.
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

use systemprompt::harness::contract::SpExtensionRegistration;

use crate::brain::{BRAIN_EXTENSION, BrainExtension};
use crate::drive::DriveExtension;
use crate::notifications::NotificationsExtension;
use crate::remote::RemoteDeskExtension;
use crate::routines::RoutinesExtension;
use crate::slack::SlackExtension;
use crate::work::WorkExtension;

#[must_use]
pub fn members() -> Vec<SpExtensionRegistration> {
    vec![
        SpExtensionRegistration::core::<DriveExtension>(DriveExtension::ID),
        SpExtensionRegistration::core::<BrainExtension>(BRAIN_EXTENSION),
        SpExtensionRegistration::core::<NotificationsExtension>(NotificationsExtension::ID),
        SpExtensionRegistration::core::<SlackExtension>(SlackExtension::ID),
        SpExtensionRegistration::core::<WorkExtension>(WorkExtension::ID),
        SpExtensionRegistration::core::<RoutinesExtension>(RoutinesExtension::ID),
        SpExtensionRegistration::core::<RemoteDeskExtension>(RemoteDeskExtension::ID),
    ]
}
