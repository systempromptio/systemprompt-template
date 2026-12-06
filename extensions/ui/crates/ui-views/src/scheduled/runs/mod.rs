//! A scheduled routine's runs: the viewer of one run and the runs panel.
//!
//! The viewer shows one run's status, timing, its conversation (drawn by the
//! transcript views when it is a session the host holds), result and log,
//! the question it waits on with its choices and a reply field, and Stop and
//! Run again. The panel lists the runs of one routine or of every routine,
//! newest first, filtered by state, with live status and Open.
//!
//! The host maps core's routine and run types onto these models; a press
//! hands it an intent and changes nothing here.

mod bindings;
mod frame;
mod look;
mod news;
mod panel;
mod viewer;
mod viewer_parts;
mod words;

pub use bindings::{run_view_bindings_in, runs_panel_bindings_in};
pub use news::{RunEntry, RunNews, RunNotify, entry_run, run_news};
pub use panel::{RUNS_PANEL_KEY, runs_panel};
pub use viewer::{RUN_VIEW_KEY, RunViewHost, run_viewer};

use systemprompt_models::session::time::Ago;
use systemprompt_ui_components::locale::Locale;

use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// Where one run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScheduledRunState {
    Queued,
    Running,
    Waiting,
    Asking,
    Done,
    Late,
    Failed,
    Blocked,
    Missed,
    Skipped,
    Cancelled,
}

impl ScheduledRunState {
    #[must_use]
    pub const fn is_live(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Running | Self::Waiting | Self::Asking
        )
    }

    #[must_use]
    pub const fn needs_you(self) -> bool {
        matches!(self, Self::Waiting | Self::Asking | Self::Blocked)
    }
}

/// What started a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunTrigger {
    Schedule,
    Manual,
    CatchUp,
    Once,
    Event,
    Retry,
}

/// One run as a row of the panel and the head of the viewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledRunRow {
    pub key: RowRef,
    pub title: String,
    pub routine: Option<String>,
    pub state: ScheduledRunState,
    pub trigger: RunTrigger,
    pub attempt: Option<u32>,
    pub started: Option<Ago>,
    pub took_seconds: Option<u64>,
    pub reason: Option<String>,
    pub unread: bool,
}

/// The question a run waits on, with the choices that answer it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunQuestion {
    pub id: RowRef,
    pub text: String,
    pub choices: Vec<String>,
}

/// Where a run's conversation lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunConversation {
    #[default]
    ReadOnly,
    Session,
    Chat,
}

/// A press on the run that is in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunAction {
    Cancel,
    Rerun,
    Answer,
    Reply,
}

/// One run with what the viewer shows beyond its row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFacts {
    pub row: ScheduledRunRow,
    pub result: Option<String>,
    pub log: Option<String>,
    pub turns: Option<u32>,
    pub cost: Option<String>,
    pub question: Option<RunQuestion>,
    pub conversation: RunConversation,
    pub can_cancel: bool,
    pub can_rerun: bool,
    pub can_reply: bool,
}

/// The run viewer's state; `run` is absent while loading or when gone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunViewModel {
    pub load: PageLoad,
    pub run: Option<RunFacts>,
    pub log_open: bool,
    pub busy: Option<RunAction>,
    pub fault: Option<String>,
    pub locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunViewIntent {
    Back,
    Cancel,
    Rerun,
    Answer(usize),
    SendReply,
    ToggleLog,
    OpenChat,
    Retry,
    AskAccess,
    Edit,
}

/// Which runs the panel lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunsScope {
    #[default]
    Routine,
    Every,
}

/// The panel's state filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunsFilter {
    #[default]
    All,
    Live,
    NeedsYou,
    Failed,
    Done,
}

impl RunsFilter {
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Live,
        Self::NeedsYou,
        Self::Failed,
        Self::Done,
    ];

    #[must_use]
    pub const fn admits(self, state: ScheduledRunState) -> bool {
        use ScheduledRunState as S;
        match self {
            Self::All => true,
            Self::Live => state.is_live(),
            Self::NeedsYou => state.needs_you(),
            Self::Failed => matches!(state, S::Failed | S::Blocked | S::Missed),
            Self::Done => matches!(state, S::Done | S::Late | S::Skipped | S::Cancelled),
        }
    }
}

/// The runs panel's state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunsPanelModel {
    pub load: PageLoad,
    pub runs: Vec<ScheduledRunRow>,
    pub scope: RunsScope,
    pub routine: Option<String>,
    pub filter: RunsFilter,
    pub more: bool,
    pub loading_more: bool,
    pub locale: Locale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunsPanelIntent {
    Open(RowRef),
    Filter(RunsFilter),
    Scope(RunsScope),
    More,
    Refresh,
    AskAccess,
}
