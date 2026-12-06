//! The plans panel and the plans dock joined to a conversation's plan files.
//!
//! [`PlansDesk`] holds the panel's and the dock's models; a press answers with
//! [`PlansEffect`]s that [`carry_with`] runs against the plan folders under the
//! conversation's working folder
//! (`RoutinesConfig::dynwork().plans_dir`). Approving a draft
//! activates its `plan.md` front; pause, resume and cancel change it the same
//! way. A phase's state is read from its `phase.md` front, and its
//! decisions from `decisions/`; an answer from the dock or a phase marked
//! done or cancelled is written to its file. Running a phase and revising a
//! plan go to the plan runner ([`PlanRunner`]) the services carry;
//! without one the presses stay drawn and are answered Withheld. A change
//! the runner makes to a plan's files is read again and redraws the panel.

mod desk;
mod desk_run;
mod files;
mod map;
mod runner;
mod runner_handle;

use std::path::PathBuf;
use std::sync::Arc;

pub use desk::PlansDesk;
pub use desk_run::signed_person;
pub use files::{PhaseRead, PlanRead, PlansFault, carry_with, list_plans, read_plan};
pub use map::{detail_among, detail_of, summary_of};
pub use runner::{PlanNews, PlanRunMode, PlanRunner, PlanWake};
pub use runner_handle::{HandleRunner, plan_runner, scope_of};

/// A change a person makes to a plan's files: its front, a decision's
/// answer, or a phase they mark done or cancel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanChange {
    Activate,
    Pause,
    Resume,
    Cancel,
    Answer {
        file: String,
        answer: String,
        picked: bool,
    },
    Phase {
        id: String,
        status: systemprompt_device_members::routines::plans::PhaseStatus,
    },
}

/// What the plans views ask of the plan files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlansEffect {
    List(PathBuf),
    Change {
        dir: PathBuf,
        change: PlanChange,
    },
    Run {
        dir: PathBuf,
        mode: PlanRunMode,
    },
    Retry {
        dir: PathBuf,
        phase: String,
        model: Option<String>,
    },
    Revise {
        dir: PathBuf,
        text: String,
    },
    Approve {
        dir: PathBuf,
        by: String,
    },
    Read {
        dir: PathBuf,
        name: String,
    },
}

/// What the plan files answered.
#[derive(Debug, Clone)]
pub enum PlansEvent {
    Listed(Result<Vec<PlanRead>, Arc<PlansFault>>),
    Changed(Result<Box<PlanRead>, Arc<PlansFault>>),
    Ran(Result<(), Arc<PlansFault>>),
    Moved(Box<PlanRead>),
    Faulted(String),
    Read { name: String, text: Option<String> },
}
