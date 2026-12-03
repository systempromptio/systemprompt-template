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
pub mod close;
pub mod floor;
pub mod flow;
pub mod install_id;
pub mod machine;
pub mod marker;
pub mod policy;
pub mod prompt;
pub mod rollout;
pub mod run;
pub mod strings;
pub mod view;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use systemprompt_ui_views::frame::WhatsNew;
use systemprompt_update::rollout::RolloutBucket;
use systemprompt_update::{
    Cancel, DeferralPolicy, DownloadProgress, ReleaseManifest, UpdateInstant, UpdatePhase,
    UpdatePrompt, UpdateStatus,
};

pub use marker::Marker;
pub use policy::{Disabled, UpdatePolicy};

// Why: OpenCode's cadence: once shortly after launch or sign-in, then every
// ten minutes.
pub const FIRST_CHECK: Duration = Duration::from_secs(5);
pub const CHECK_EVERY: Duration = Duration::from_mins(10);

/// The update choices the window file keeps.
///
/// Whether a found update downloads by itself, whether release notes show
/// after an update, the version the person last launched, the version the
/// update flow last announced, whether closing the window keeps the app
/// running and whether the first close has said so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedUpdate {
    pub auto_download: bool,
    pub release_notes: bool,
    pub last_seen: Option<String>,
    pub announced: Option<String>,
    pub keep_running: bool,
    pub close_noted: bool,
}

impl Default for SavedUpdate {
    fn default() -> Self {
        Self {
            auto_download: true,
            release_notes: true,
            last_seen: None,
            announced: None,
            keep_running: true,
            close_noted: false,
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
    // Why: the update prompt's next moment, by its round, so a re-armed
    // reminder leaves the earlier one without effect.
    Remind {
        round: u64,
        after: Duration,
    },
    // Why: the window goes while the app keeps running.
    Hide,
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
    // Why: the install id, read or made once under the data directory.
    InstallId(uuid::Uuid),
    Remind(u64),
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
    pub rollout: RolloutState,
    pub prompt: UpdatePrompt,
    pub prompt_round: u64,
    pub flow: FlowState,
    pub clock: fn() -> UpdateInstant,
}

/// Where the update flow stands beside the prompt.
///
/// Whether the flow dialog is open, whether the last restart failed, whether
/// the app is quitting for an install, and whether the first-close note shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlowState {
    pub open: bool,
    pub restart_failed: bool,
    pub quitting: bool,
    pub close_note: bool,
}

/// What the staged rollout weighs for this install.
///
/// The install's bucket, the instance's floor and organization when known,
/// the version the rollout holds back, and whether the offered release is
/// required.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RolloutState {
    pub bucket: Option<RolloutBucket>,
    pub floor: Option<String>,
    pub organization: Option<String>,
    pub held: Option<String>,
    pub required: bool,
}

// Why: the wall clock the prompt reads; tests put a fixed one in its place.
#[must_use]
pub fn wall_clock() -> UpdateInstant {
    UpdateInstant(u64::try_from(Utc::now().timestamp()).unwrap_or(0))
}

impl UpdateState {
    #[must_use]
    pub fn new(policy: UpdatePolicy, saved: SavedUpdate) -> Self {
        let phase = if policy.off.is_some() {
            UpdatePhase::Disabled
        } else {
            UpdatePhase::Unknown
        };
        let prompt = UpdatePrompt::new(DeferralPolicy::default(), saved.announced.clone());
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
            rollout: RolloutState::default(),
            prompt,
            prompt_round: 0,
            flow: FlowState::default(),
            clock: wall_clock,
        }
    }
}

#[must_use]
pub fn describe(failure: &Failure) -> String {
    match failure {
        Failure::Off(why) => why.reason().to_owned(),
        Failure::Cancelled => String::new(),
        Failure::Message(cause) => cause.clone(),
    }
}
