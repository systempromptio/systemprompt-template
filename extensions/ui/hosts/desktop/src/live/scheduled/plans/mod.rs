//! The plans panel and the plans dock joined to a conversation's plan files.
//!
//! [`PlansDesk`] holds the panel's and the dock's models; a press answers with
//! [`PlansEffect`]s that [`carry`] runs against the plan folders under the
//! conversation's working folder
//! ([`PLANS_DIR`](systemprompt_routines::plans::PLANS_DIR)). Approving a draft
//! activates its `plan.md` front; pause, resume and cancel change it the same
//! way. A phase's state is read from its `phase.md` front.

mod desk;
mod files;
mod map;

use std::path::PathBuf;
use std::sync::Arc;

pub use desk::PlansDesk;
pub use files::{PhaseRead, PlanRead, PlansFault, carry, list_plans};
pub use map::{detail_of, summary_of};

/// A change a person makes to a plan's front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanChange {
    Activate,
    Pause,
    Resume,
    Cancel,
}

/// What the plans views ask of the plan files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlansEffect {
    List(PathBuf),
    Change { dir: PathBuf, change: PlanChange },
}

/// What the plan files answered.
#[derive(Debug, Clone)]
pub enum PlansEvent {
    Listed(Result<Vec<PlanRead>, Arc<PlansFault>>),
    Changed(Result<Box<PlanRead>, Arc<PlansFault>>),
}
