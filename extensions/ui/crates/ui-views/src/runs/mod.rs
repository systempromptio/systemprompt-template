//! The pages around a run besides its events (which are the transcript):
//!
//! the agents a conversation or a run can start with, a run's outputs, the
//! sheet that starts a run (agent, mode with why it is unavailable, prompt, an
//! optional repository, and a refused address), the confirmation that cancels
//! one, and the schedules that start runs (list, create, pause, resume, run
//! now, and what the last change did).
//!
//! Each page takes a plain model the host reads from its client; a press
//! hands the host an intent. Text fields are the host's `TextEdit`s, lent
//! each frame through a lens.

mod agents;
mod bindings;
#[cfg(test)]
mod locale_tests;
mod outputs;
mod page;
mod schedules;
mod start;
mod strings;

pub use agents::agents;
pub use bindings::{
    agents_bindings, agents_bindings_in, cancel_bindings, cancel_bindings_in, schedules_bindings,
    schedules_bindings_in, start_bindings, start_bindings_in,
};
pub use outputs::outputs;
pub use schedules::{ScheduleFields, schedules};
pub use start::{StartFields, cancel_card, start_sheet};

use systemprompt_screens::governance::Ago;
use systemprompt_ui_components::locale::Locale;

use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// One agent that can be chosen: its name and what it says it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentChoice {
    pub name: String,
    pub description: String,
}

/// The agents page. `chosen` is the agent the next conversation or run
/// starts with; `locale` is the language every run page speaks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentsModel {
    pub load: PageLoad,
    pub agents: Vec<AgentChoice>,
    pub chosen: Option<String>,
    pub locale: Locale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentsIntent {
    Choose(RowRef),
    Refresh,
}

/// One output of a run: the tool that produced it, what it returned and
/// when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputItem {
    pub key: String,
    pub tool: String,
    pub body: String,
    pub ago: Ago,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutputsModel {
    pub load: PageLoad,
    pub outputs: Vec<OutputItem>,
    pub locale: Locale,
}

/// Whether the instance runs a started run, and why not.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StartMode {
    #[default]
    Checking,
    Available,
    Unavailable {
        reason: String,
    },
}

/// Where the start sheet stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum StartPhase {
    #[default]
    Editing,
    Starting,
    AddressFault,
    Refused {
        cause: String,
    },
    Started {
        title: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartModel {
    pub agents: Vec<String>,
    pub agent: Option<usize>,
    pub mode: StartMode,
    pub phase: StartPhase,
    pub locale: Locale,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum StartIntent {
    PickAgent(usize),
    Start,
    OpenStarted,
}

/// The cancel confirmation: in flight, or refused with why.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelModel {
    pub cancelling: bool,
    pub fault: Option<String>,
    pub locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelIntent {
    Keep,
    Confirm,
}

/// One schedule: its name, agent and cadence, whether it is paused and
/// why, when it runs next and last ran, and whether a change is in flight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleItem {
    pub key: RowRef,
    pub name: String,
    pub agent: String,
    pub cadence: String,
    pub paused: Option<String>,
    pub next: Option<String>,
    pub last: Option<Ago>,
    pub changing: bool,
}

/// What the last change to a schedule did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleNote {
    Saved { name: String },
    Fired { name: String },
    Refused { cause: String },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SchedulesModel {
    pub load: PageLoad,
    pub schedules: Vec<ScheduleItem>,
    pub note: Option<ScheduleNote>,
    pub form_open: bool,
    pub creating: bool,
    pub agents: Vec<String>,
    pub agent: Option<usize>,
    pub locale: Locale,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulesIntent {
    Refresh,
    Pause(RowRef),
    Resume(RowRef),
    RunNow(RowRef),
    OpenForm,
    CloseForm,
    PickAgent(usize),
    Create,
}
