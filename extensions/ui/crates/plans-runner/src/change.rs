//! What a host sends the plans runner and the changes it publishes.

use std::path::PathBuf;

use systemprompt_device_members::routines::plans::PhaseStatus;

use crate::machine::Milestone;
use crate::mode::{PlanRunMode, PlanRunScope};
use crate::reason::Reason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlansCommand {
    Run {
        dir: PathBuf,
        mode: PlanRunMode,
        scope: PlanRunScope,
        model: Option<String>,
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
    Answered {
        dir: PathBuf,
    },
    Finish {
        dir: PathBuf,
        phase: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Phase(PhaseStatus),
    Milestone(Milestone),
    Refused(Reason),
    Revised,
    Answered,
    Stepped,
    Ended,
    Faulted(Reason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanChange {
    pub dir: PathBuf,
    pub phase: Option<String>,
    pub kind: ChangeKind,
}
