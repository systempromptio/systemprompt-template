//! The window's side of the desktop update, over core's `systemprompt-update`:
//! what the updater holds ([`UpdateState`]), what it asks the tokio side to do
//! ([`UpdateEffect`]) and what comes back ([`UpdateEvent`]).
//!
//! As `OpenCode`'s updater does, it checks shortly after sign-in and every ten
//! minutes, downloads a found update by itself when the setting allows, keeps a
//! verified download ready across a restart, and hands off to the installer
//! (Windows) or installs and relaunches (macOS, Linux) on Restart to update. A
//! failed step goes back to the last good phase with its cause shown. A build
//! that cannot update itself is Disabled with the reason (`policy`). The result
//! an installer leaves for the next launch is read once (`marker`), which
//! raises the toast and What's New.

pub mod actions;
pub mod floor;
pub mod machine;
pub mod marker;
pub mod policy;
pub mod run;
pub mod strings;
pub mod view;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use systemprompt_ui_views::frame::WhatsNew;
use systemprompt_update::{Cancel, DownloadProgress, ReleaseManifest, UpdatePhase, UpdateStatus};

pub use marker::Marker;
pub use policy::{Disabled, UpdatePolicy};

// Why: OpenCode's cadence: once shortly after launch or sign-in, then every
// ten minutes.
pub const FIRST_CHECK: Duration = Duration::from_secs(5);
pub const CHECK_EVERY: Duration = Duration::from_mins(10);

/// The update choices the window file keeps: whether a found update
/// downloads by itself, whether release notes show after an update, and
/// the version the person last launched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedUpdate {
    pub auto_download: bool,
    pub release_notes: bool,
    pub last_seen: Option<String>,
}

impl Default for SavedUpdate {
    fn default() -> Self {
        Self {
            auto_download: true,
            release_notes: true,
            last_seen: None,
        }
    }
}

/// Why a step did not finish: the build or the instance cannot update at
/// all, the person cancelled the download, or a cause to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Off(Disabled),
    Cancelled,
    Message(String),
}

impl Failure {
    // Why: the update pane shows a cause as its words; the step is retried,
    // never inspected.
    pub(super) fn shown(cause: &dyn std::error::Error) -> Self {
        Self::Message(cause.to_string())
    }
}

/// A finished check: where the running build stands, the newest release,
/// and the verified download already on disk for it, if any.
#[derive(Debug, Clone)]
pub struct Checked {
    pub status: UpdateStatus,
    pub manifest: ReleaseManifest,
    pub staged: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub enum UpdateEffect {
    // Why: the next scheduled check, by its round, so a re-armed timer
    // leaves the earlier one without effect.
    Wake {
        round: u64,
        after: Duration,
    },
    Check {
        fresh: bool,
    },
    Download {
        manifest: ReleaseManifest,
        cancel: Cancel,
    },
    Cancel(Cancel),
    Install {
        artifact: PathBuf,
        manifest: ReleaseManifest,
    },
    // Why: the release notes' page, when the feed names one and carries no
    // notes of its own.
    OpenNotes(String),
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Due(u64),
    // Why: what the last install left for this launch, read once.
    Marker(Option<Marker>),
    Checked(Result<Checked, Failure>),
    Progress(DownloadProgress),
    Downloaded(Result<PathBuf, Failure>),
    Installed(Result<(), Failure>),
}

/// The updater as the window holds it:
///
/// core's phase and the release it names, the verified download, the last
/// check, the last step's failure, the flyout, Later, a manual check in flight,
/// the download's cancel, the What's New dialog and the saved choices.
#[derive(Debug, Clone)]
pub struct UpdateState {
    pub policy: UpdatePolicy,
    pub saved: SavedUpdate,
    pub phase: UpdatePhase,
    // Why: the phase a check or a step started from, which a failure
    // returns to.
    pub settled: UpdatePhase,
    pub manifest: Option<ReleaseManifest>,
    pub staged: Option<PathBuf>,
    pub checked_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
    pub flyout: bool,
    pub snoozed: bool,
    pub manual: bool,
    pub cancel: Option<Cancel>,
    pub whats_new: Option<WhatsNew>,
    pub round: u64,
}

impl UpdateState {
    #[must_use]
    pub fn new(policy: UpdatePolicy, saved: SavedUpdate) -> Self {
        let phase = if policy.off.is_some() {
            UpdatePhase::Disabled
        } else {
            UpdatePhase::Unknown
        };
        Self {
            policy,
            saved,
            settled: phase.clone(),
            phase,
            manifest: None,
            staged: None,
            checked_at: None,
            error: None,
            flyout: false,
            snoozed: false,
            manual: false,
            cancel: None,
            whats_new: None,
            round: 0,
        }
    }
}
