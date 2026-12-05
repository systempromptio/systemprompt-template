//! What this product names that core holds no default for: the host id it
//! presents to an instance, the per-project configuration layout, the
//! routines client's routes, folders and origin keys, the farm it runs on,
//! and the remote-control protocol its paired phones speak.
//!
//! The window and the headless commands compose from these, so a session or a
//! plan one writes is the other's. The phone reads the same remote-control
//! protocol from `systemprompt-ui-phone`'s own copy of these two constants,
//! which must stay equal to the ones here.

use systemprompt_engine::config::Layout;
use systemprompt_harness_brand::Identity;
use systemprompt_identifiers::{HostId, McpServerId};
use systemprompt_remote::RemoteProtocol;
use systemprompt_routines::RoutinesConfig;
use systemprompt_routines::farm::{FarmConfig, FarmRetryPolicy};

pub const HOST: &str = "harness";
pub const SETTINGS_FILE: &str = "harness.json";
pub const PLANS_DIR: &str = ".dynwork/plans";
pub const REMOTE_PROLOGUE: &[u8] = b"dynwork-remote";
pub const PAIRING_SCHEME: &str = "dynwork://pair#";

const ROUTINES_PATH: &str = "/api/dynwork/routines/v1";
const CHATS_PATH: &str = "/api/dynwork/chats/v1";
const ROUTINE_CONTEXT: &str = "dynwork_routine";
const PLAN_CONTEXT: &str = "dynwork_plan";
const FARM_SERVER: &str = "dynapps-farm";

#[must_use]
pub fn host() -> HostId {
    HostId::new(HOST)
}

#[must_use]
pub fn layout(identity: &Identity) -> Layout {
    Layout::new(identity.config_dir_name(), SETTINGS_FILE)
}

#[must_use]
pub fn routines_config() -> RoutinesConfig {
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
