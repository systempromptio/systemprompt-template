//! What a composing host supplies to the routines client.
//!
//! The instance routes it syncs routines and chats through, the folder plans
//! live under inside a conversation's working folder, the origin keys that
//! link a farm task back to its routine and to its plan, and the farm it runs
//! on. The keys are written into the farm's origin context exactly as the
//! host names them; [`RoutinesConfig::dynwork`] holds the values this
//! template's product names.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::path::PathBuf;

use systemprompt::identifiers::McpServerId;

use crate::routines::farm::{FarmConfig, FarmRetryPolicy};

/// The host-supplied routes, folders and labels of the routines client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutinesConfig {
    pub routines_path: String,
    pub chats_path: String,
    pub plans_dir: PathBuf,
    pub routine_context: String,
    pub plan_context: String,
    pub farm: FarmConfig,
}

impl RoutinesConfig {
    pub fn dynwork() -> Self {
        Self {
            routines_path: "/api/dynwork/routines/v1".to_owned(),
            chats_path: "/api/dynwork/chats/v1".to_owned(),
            plans_dir: PathBuf::from(".dynwork/plans"),
            routine_context: "dynwork_routine".to_owned(),
            plan_context: "dynwork_plan".to_owned(),
            farm: FarmConfig {
                server: McpServerId::new("dynapps-farm"),
                policy: FarmRetryPolicy::default(),
            },
        }
    }
}
