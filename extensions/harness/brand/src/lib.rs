//! Compile-time product identity per brand and channel.
//!
//! A build is one brand and one channel. The brand is `systemprompt`; the
//! channel is chosen by the cargo features `channel-canary` or `channel-dev`
//! (default `internal`). Every channel of every brand has its own app id, URL
//! scheme, data root and display name, so any number of them install side by
//! side and never read each other's accounts, sessions or settings.
//!
//! A Dev build opens on the local server, `http://localhost:8080` (the HTTP
//! port `just setup-local` writes into the local profile), or on the address
//! in `SYSTEMPROMPT_HARNESS_DEV_INSTANCE` when the build sets it; a release
//! build names an instance only when that instance serves a harness host.
//!
//! [`identity()`] is the identity this binary was built as; [`Identity::of`]
//! and [`Identity::ALL`] expose the whole table so tooling can check that no
//! two builds collide.

use std::path::PathBuf;

mod brand;
mod channel;
mod identity;

pub use brand::Brand;
pub use channel::Channel;
pub use identity::{Identity, identity};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const CONFIG_DIR_NAME: &str = ".harness";

// Why: the local profile's port is chosen at setup time (`http_port`, 8080 by
// default), so a build against another port names it at compile time rather
// than the app guessing at run time.
const DEV_INSTANCE: &str = match option_env!("SYSTEMPROMPT_HARNESS_DEV_INSTANCE") {
    Some(address) => address,
    // Why: `localhost`, not `127.0.0.1`: the browser half of sign-in is a
    // passkey, and WebAuthn refuses an IP address as the relying party.
    None => "http://localhost:8080",
};

// Why: Windows always has %LOCALAPPDATA%, but a stripped service account or a
// CI sandbox can lack a known folder; the profile's conventional location keeps
// the data root absolute when a home directory is known.
fn local_data_base() -> PathBuf {
    dirs::data_local_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("AppData").join("Local")))
        .unwrap_or_else(|| PathBuf::from("."))
}
