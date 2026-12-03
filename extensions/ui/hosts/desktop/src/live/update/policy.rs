//! Whether this build updates itself, decided from what the host knows:
//!
//! a debug build never does; a release build does when it runs from where its
//! package puts it (beside the uninstaller the Windows installer writes, inside
//! a macOS `.app` bundle, beside the `.desktop` file of the Linux tarball).
//!
//! `SYSTEMPROMPT_HARNESS_UPDATE=1` turns it on for any build (a test or the
//! walk), `=0` off; `SYSTEMPROMPT_HARNESS_UPDATE_FEED` names the feed's base
//! address in place of the signed-in instance's.

use std::path::Path;

use systemprompt_harness_brand::{Channel as BrandChannel, Identity};
use systemprompt_update::{Channel, platform_slug};

use super::strings;

pub const ENABLE_VAR: &str = "SYSTEMPROMPT_HARNESS_UPDATE";
pub const FEED_VAR: &str = "SYSTEMPROMPT_HARNESS_UPDATE_FEED";
// Why: the file NSIS writes into the install directory
// (packaging/harness/windows/harness.nsi).
const UNINSTALLER: &str = "uninstall.exe";

/// Why this build does not update itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disabled {
    DebugBuild,
    Unpackaged,
    Unsupported,
    SignedOut,
    NotPublished,
    TurnedOff,
}

impl Disabled {
    #[must_use]
    pub const fn reason(self) -> &'static str {
        match self {
            Self::DebugBuild => strings::OFF_DEBUG,
            Self::Unpackaged => strings::OFF_UNPACKAGED,
            Self::Unsupported => strings::OFF_UNSUPPORTED,
            Self::SignedOut => strings::OFF_SIGNED_OUT,
            Self::NotPublished => strings::OFF_NOT_PUBLISHED,
            Self::TurnedOff => strings::OFF_TURNED_OFF,
        }
    }

    // Why: a feed with nothing published yet, or no one signed in at the
    // moment of the check, can change while the app runs; the build itself
    // does not, so only these leave the next check armed.
    #[must_use]
    pub const fn transient(self) -> bool {
        matches!(self, Self::SignedOut | Self::NotPublished)
    }
}

/// What the window's updater starts from: the version running, its release
/// channel, and why it does not update itself, if it does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePolicy {
    pub version: String,
    pub channel: &'static str,
    pub off: Option<Disabled>,
}

impl Default for UpdatePolicy {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            channel: BrandChannel::Internal.key(),
            off: Some(Disabled::Unpackaged),
        }
    }
}

// Why: the feed's channel: the internal track reads the default feed, the
// others ask for their own.
#[must_use]
pub fn feed_channel(channel: BrandChannel) -> Option<Channel> {
    match channel {
        BrandChannel::Internal => None,
        other => Channel::try_new(other.key()).ok(),
    }
}

#[must_use]
pub fn forced(value: Option<&str>) -> Option<bool> {
    match value.map(str::trim) {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

// Why: the package each platform ships, recognised from the running file.
#[must_use]
pub fn packaged(exe: &Path) -> bool {
    let Some(dir) = exe.parent() else {
        return false;
    };
    match std::env::consts::OS {
        "windows" => dir.join(UNINSTALLER).is_file(),
        "macos" => exe
            .ancestors()
            .any(|p| p.extension().is_some_and(|e| e == "app")),
        _ => std::fs::read_dir(dir).is_ok_and(|entries| {
            entries
                .filter_map(Result::ok)
                .any(|entry| entry.path().extension().is_some_and(|e| e == "desktop"))
        }),
    }
}

#[must_use]
pub const fn decide(
    forced: Option<bool>,
    debug: bool,
    supported: bool,
    packaged: bool,
) -> Option<Disabled> {
    match forced {
        Some(false) => Some(Disabled::TurnedOff),
        _ if !supported => Some(Disabled::Unsupported),
        None if debug => Some(Disabled::DebugBuild),
        None if !packaged => Some(Disabled::Unpackaged),
        Some(true) | None => None,
    }
}

#[must_use]
pub fn of(identity: &Identity) -> UpdatePolicy {
    // Why: discard-ok: an unset override leaves the build's own answer.
    let value = std::env::var(ENABLE_VAR).ok();
    let exe = std::env::current_exe().ok();
    let off = decide(
        forced(value.as_deref()),
        cfg!(debug_assertions),
        platform_slug().is_some(),
        exe.as_deref().is_some_and(packaged),
    );
    tracing::info!(?off, "the desktop update policy");
    UpdatePolicy {
        version: identity.version().to_owned(),
        channel: identity.channel().key(),
        off,
    }
}
