//! The desktop update as `DynWork` shows it: the title bar pill, the update
//! flow dialog, the keep-running-when-closed row with its first-close
//! explanation, and the update part of About.
//!
//! The pill reads the update's phase (available, downloading with its
//! progress, ready, required with a countdown, failed with retry); a version
//! the staged rollout holds back draws nothing. The flow says what is new
//! and offers Later, Tonight, On quit and Restart now; a required update
//! offers Restart now alone and cannot be dismissed. The host maps its
//! updater's state onto these models; a press hands it an intent and
//! changes nothing here.

mod about;
mod bindings;
mod close;
mod flow;
mod pill;
mod words;

pub use about::{UPDATE_ABOUT_KEY, update_about};
pub use bindings::update_flow_bindings_in;
pub use close::{KEEP_RUNNING_KEY, KEEP_RUNNING_NOTE_KEY, keep_running_note, keep_running_row};
pub use flow::{UPDATE_FLOW_KEY, update_flow};
pub use pill::{UPDATE_PILL_KEY, update_pill};

use systemprompt_ui_components::locale::Locale;

/// Where the update stands, as the title bar pill reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdatePillPhase {
    #[default]
    Quiet,
    // Why: a version the staged rollout holds back for this install: the
    // pill stays out, as `DynWork`'s does.
    Held {
        version: String,
    },
    Available {
        version: String,
    },
    Downloading {
        version: String,
        percent: Option<u8>,
    },
    Ready {
        version: String,
    },
    Required {
        version: String,
        seconds_left: u32,
    },
    Installing {
        version: String,
    },
    Failed {
        version: String,
    },
}

/// What the title bar pill draws.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdatePillModel {
    pub locale: Locale,
    pub phase: UpdatePillPhase,
}

/// Where the flow's update stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateFlowStage {
    #[default]
    Ready,
    Downloading {
        percent: Option<u8>,
    },
    Tonight,
    OnQuit,
    Installing,
    Failed {
        reason: String,
    },
}

/// How the release notes of the version read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateNotes {
    #[default]
    Loading,
    Ready(Vec<String>),
    Empty,
    Offline,
    Refused,
    Failed {
        reason: String,
    },
}

/// What the update flow dialog draws; `required` holds the seconds left
/// before a required update restarts by itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateFlowModel {
    pub locale: Locale,
    pub open: bool,
    pub version: String,
    pub current: String,
    pub stage: UpdateFlowStage,
    pub notes: UpdateNotes,
    pub required: Option<u32>,
}

impl UpdateFlowModel {
    #[must_use]
    pub const fn is_required(&self) -> bool {
        self.required.is_some()
    }
}

/// The keep-running-when-closed preference and its first-close note.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeepRunningModel {
    pub locale: Locale,
    pub app: String,
    pub on: bool,
    pub first_close: bool,
}

/// What About says about updates, after `DynWork`'s about model.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateAboutStatus {
    #[default]
    Hidden,
    Idle,
    Checking,
    Current,
    Failed,
    Downloading {
        version: String,
    },
    Available {
        version: String,
        install: bool,
    },
}

/// The update part of About: the version, its channel, the rollout group
/// when the host shows one, and the update button with its sentence.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateAboutModel {
    pub locale: Locale,
    pub app: String,
    pub version: String,
    pub channel: String,
    pub cohort: Option<String>,
    pub status: UpdateAboutStatus,
}

/// A press in the update views, for the host to act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpdateFlowIntent {
    Open,
    Later,
    Tonight,
    OnQuit,
    RestartNow,
    Retry,
    Check,
    DownloadPage,
    ToggleKeepRunning,
    KeepRunning,
    QuitInstead,
    Support,
}

// Why: a countdown as minutes and seconds, the way a clock reads it.
pub(crate) fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
