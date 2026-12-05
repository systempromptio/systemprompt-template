//! What this product names that core holds no default for.
//!
//! The host id it presents to an instance, the per-project configuration layout
//! and the remote-control protocol its paired phones speak. The routines
//! client's routes, plans folder, origin keys and farm are
//! `RoutinesConfig::dynwork` in `systemprompt-device-members`, which both
//! compositions seed.
//!
//! The window and the headless commands compose from these, so a session or a
//! plan one writes is the other's. The phone reads the same remote-control
//! protocol from `systemprompt-ui-phone`'s own copy of these two constants,
//! which must stay equal to the ones here.

use systemprompt_engine::config::Layout;
use systemprompt_harness_brand::Identity;
use systemprompt_identifiers::HostId;
use systemprompt_remote::RemoteProtocol;

pub const HOST: &str = "harness";
pub const SETTINGS_FILE: &str = "harness.json";
pub const REMOTE_PROLOGUE: &[u8] = b"dynwork-remote";
pub const PAIRING_SCHEME: &str = "dynwork://pair#";

#[must_use]
pub fn host() -> HostId {
    HostId::new(HOST)
}

#[must_use]
pub fn layout(identity: &Identity) -> Layout {
    Layout::new(identity.config_dir_name(), SETTINGS_FILE)
}

#[must_use]
pub fn remote_protocol() -> RemoteProtocol {
    RemoteProtocol::new(REMOTE_PROLOGUE, PAIRING_SCHEME)
}
