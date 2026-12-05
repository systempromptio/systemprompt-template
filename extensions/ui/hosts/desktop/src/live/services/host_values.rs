//! The values this host supplies where core holds no default: the engine's
//! settings file, the routines member's routes, folders and origin keys, and
//! the remote-control protocol a paired phone must share.
//!
//! They are the names every install and paired phone already uses, so a
//! change here is a change of wire format.

use systemprompt_identifiers::McpServerId;
use systemprompt_remote::RemoteProtocol;
use systemprompt_routines::RoutinesConfig;
use systemprompt_routines::farm::{FarmConfig, FarmRetryPolicy};
use systemprompt_ui_views::remote::protocol::{PAIRING_SCHEME, REMOTE_PROLOGUE};

pub(crate) const SETTINGS_FILE: &str = "harness.json";

// Why: the folder a conversation's plans live under, inside its working folder.
pub const PLANS_DIR: &str = ".dynwork/plans";

const ROUTINES_PATH: &str = "/api/dynwork/routines/v1";
const CHATS_PATH: &str = "/api/dynwork/chats/v1";
const ROUTINE_CONTEXT: &str = "dynwork_routine";
const PLAN_CONTEXT: &str = "dynwork_plan";
const FARM_SERVER: &str = "dynapps-farm";

pub(crate) fn routines() -> RoutinesConfig {
    RoutinesConfig {
        routines_path: ROUTINES_PATH.to_owned(),
        chats_path: CHATS_PATH.to_owned(),
        plans_dir: PLANS_DIR.into(),
        routine_context: ROUTINE_CONTEXT.to_owned(),
        plan_context: PLAN_CONTEXT.to_owned(),
        farm: FarmConfig {
            server: McpServerId::new(FARM_SERVER),
            policy: FarmRetryPolicy::default(),
        },
    }
}

#[must_use]
pub fn remote_protocol() -> RemoteProtocol {
    RemoteProtocol::new(REMOTE_PROLOGUE, PAIRING_SCHEME)
}
