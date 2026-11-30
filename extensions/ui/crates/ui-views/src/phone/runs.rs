//! The Runs destination. A run is a session: it is listed in the drawer
//! beside past conversations (`sessions`), and opens here as its events on
//! the shared transcript (`runs/run/<context>`) with the session header
//! showing its state and mode, a line for what it waits on, the composer
//! that steers it and the confirmation that cancels it; its outputs are
//! `runs/outputs/<context>` and the sheet that starts one is `runs` (or
//! `runs/start`). The host holds the one run the shell asks for
//! ([`RunsAsk`]), tagged with a generation like a conversation.

use std::fmt;
use std::time::SystemTime;

use systemprompt_mobile::{
    ExecutionMode, Feature, RunDetailSnapshot, RunListSnapshot, RunSchedulesSnapshot, SessionState,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextEdit};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::chat::Opening;
use super::{Destination, PhoneShell, Route};
use crate::composer::ComposerState;
use crate::frame::SizeClass;
use crate::transcript::TranscriptState;

pub const ID: &str = "runs";
pub const LABEL: &str = "Runs";
pub const START: &str = "start";
pub const RUN: &str = "run/";
pub const OUTPUTS: &str = "outputs/";

/// What a route of this destination shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunPage {
    Start,
    Run(String),
    Outputs(String),
}

#[must_use]
pub fn page_of(route: &Route) -> Option<RunPage> {
    if route.destination != ID {
        return None;
    }
    let page = route.page.as_deref();
    match page {
        None | Some(START) => Some(RunPage::Start),
        Some(page) => {
            let named = |prefix: &str| page.strip_prefix(prefix).filter(|c| !c.is_empty());
            named(RUN)
                .map(|c| RunPage::Run(c.to_owned()))
                .or_else(|| named(OUTPUTS).map(|c| RunPage::Outputs(c.to_owned())))
        },
    }
}

#[must_use]
pub fn run_route(context: &str) -> Route {
    Route {
        destination: ID.to_owned(),
        page: Some(format!("{RUN}{context}")),
    }
}

#[must_use]
pub fn outputs_route(context: &str) -> Route {
    Route {
        destination: ID.to_owned(),
        page: Some(format!("{OUTPUTS}{context}")),
    }
}

/// What the Runs destination asks the host to do with the library's runs.
#[derive(Clone, PartialEq, Eq)]
pub enum RunsAsk {
    Refresh,
    NextPage,
    Filter {
        states: Vec<SessionState>,
        modes: Vec<ExecutionMode>,
    },
    Start {
        agent: String,
        prompt: String,
        repository: Option<(String, String)>,
    },
    Open {
        context: String,
        generation: u64,
    },
    Release,
    RefreshRun,
    Cancel,
    Steer {
        text: String,
    },
    RefreshSchedules,
    CreateSchedule {
        name: String,
        agent: String,
        prompt: String,
        cron: String,
    },
    Pause(String),
    Resume(String),
    RunNow(String),
}

// Why: a prompt and a steer are what the person wrote; no log line carries
// them.
impl fmt::Debug for RunsAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refresh => f.write_str("Refresh"),
            Self::NextPage => f.write_str("NextPage"),
            Self::Filter { states, modes } => write!(f, "Filter {{ {states:?}, {modes:?} }}"),
            Self::Start { agent, .. } => write!(f, "Start {{ agent: {agent:?} }}"),
            Self::Open {
                context,
                generation,
            } => write!(
                f,
                "Open {{ context: {context:?}, generation: {generation} }}"
            ),
            Self::Release => f.write_str("Release"),
            Self::RefreshRun => f.write_str("RefreshRun"),
            Self::Cancel => f.write_str("Cancel"),
            Self::Steer { .. } => f.write_str("Steer"),
            Self::RefreshSchedules => f.write_str("RefreshSchedules"),
            Self::CreateSchedule { name, .. } => write!(f, "CreateSchedule {{ name: {name:?} }}"),
            Self::Pause(id) => write!(f, "Pause({id:?})"),
            Self::Resume(id) => write!(f, "Resume({id:?})"),
            Self::RunNow(id) => write!(f, "RunNow({id:?})"),
        }
    }
}

/// The start sheet's draft: the agent chosen and what was typed.
#[derive(Default)]
pub struct StartDraft {
    pub agent: Option<usize>,
    pub prompt: TextEdit,
    pub repository: TextEdit,
    pub git_ref: TextEdit,
    pub asked: bool,
    pub address_fault: bool,
}

/// The schedule form's draft.
#[derive(Default)]
pub struct ScheduleDraft {
    pub open: bool,
    pub agent: Option<usize>,
    pub name: TextEdit,
    pub prompt: TextEdit,
    pub cron: TextEdit,
    pub sent: bool,
}

/// What the Runs and Schedules destinations hold: the list, schedules and
/// open run the host watches, with when each was read; the open run's
/// transcript and steer; and the drafts of the start sheet and the form.
#[derive(Default)]
pub struct RunsState {
    pub list: Option<RunListSnapshot>,
    pub list_at: Option<SystemTime>,
    pub detail: Option<RunDetailSnapshot>,
    pub detail_at: Option<SystemTime>,
    pub held: Option<String>,
    pub generation: u64,
    pub opening: Opening,
    pub transcript: TranscriptState,
    pub steer: ComposerState,
    pub confirming_cancel: bool,
    pub schedules: Option<RunSchedulesSnapshot>,
    pub schedules_at: Option<SystemTime>,
    pub start: StartDraft,
    pub form: ScheduleDraft,
}

impl fmt::Debug for RunsState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RunsState")
            .field("held", &self.held)
            .field("opening", &self.opening)
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

/// The Runs destination, listed in `destinations::ALL` as `&runs::RUNS`.
/// A run is a row of the drawer's session list, so Runs has no entry of its
/// own at the drawer's foot.
#[derive(Debug, Clone, Copy)]
pub struct Runs;

pub static RUNS: Runs = Runs;

impl Destination for Runs {
    fn id(&self) -> &'static str {
        ID
    }

    fn feature(&self) -> Feature {
        Feature::Runs
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn icon(&self) -> &'static Icon {
        &glyphs::ARROW_RIGHT
    }

    fn count(&self, _shell: &PhoneShell) -> Option<u64> {
        None
    }

    fn in_drawer(&self) -> bool {
        false
    }

    fn page(&self, t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
        super::runs_page::page(t, shell, route, size)
    }

    fn composer(
        &self,
        t: &'static Tokens,
        shell: &PhoneShell,
        route: &Route,
        size: SizeClass,
    ) -> Option<El> {
        super::runs_page::dock(t, shell, route, size)
    }

    fn header(
        &self,
        t: &'static Tokens,
        shell: &PhoneShell,
        route: &Route,
        size: SizeClass,
    ) -> Option<El> {
        super::runs_page::header(t, shell, route, size)
    }
}
