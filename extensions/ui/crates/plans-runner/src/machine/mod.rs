//! The lifecycle of one phase of a plan: one state, one pure transition and
//! the effects the runner turns into calls (a port of `DynWork`'s machine.ts).
//!
//! A working phase carries the runner's attempt, so a result of an attempt that
//! was cancelled, retried or cut by a restart is ignored.

mod count;
mod disk;
mod transition;

pub use count::{counted, short};
pub use disk::{DiskPlace, from_disk, to_disk};
pub use transition::transition;

use crate::reason::Reason;

pub const COMPLETE: &str = "PHASE COMPLETE";
pub const PERMISSION_DETAIL: &str = "permission";
pub const DEFAULT_ROUNDS: u32 = 3;

pub const RESUME: &str = "You stopped before the phase was finished. Continue where you left off, and end your last message with the line PHASE COMPLETE when the whole phase is done.";
pub const ANSWERED: &str = "Decisions of this phase were answered (listed below). If an answer changes what you did, redo that part; then continue, and end your last message with the line PHASE COMPLETE when the phase is done.";
pub const AGAIN: &str = "A person asked for one more round of this phase. Look again at what blocked it, fix it, and end your last message with the line PHASE COMPLETE when the phase is done.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitReason {
    Decision,
    Check,
    Permission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Pending,
    Running {
        attempt: u64,
        round: u32,
        session: Option<String>,
    },
    Verifying {
        attempt: u64,
        round: u32,
        session: String,
    },
    // Why: a permission wait keeps its attempt (the session is still the
    // runner's to follow); a decision or check wait has none.
    Waiting {
        reason: WaitReason,
        detail: String,
        message: Option<Reason>,
        attempt: Option<u64>,
        round: u32,
        session: Option<String>,
    },
    Person,
    Interrupted {
        round: u32,
        session: String,
    },
    Done {
        round: u32,
    },
    Blocked {
        reason: Reason,
        round: u32,
        session: Option<String>,
    },
    Cancelled,
}

impl State {
    pub const fn attempt(&self) -> Option<u64> {
        match self {
            Self::Running { attempt, .. } | Self::Verifying { attempt, .. } => Some(*attempt),
            Self::Waiting { attempt, .. } => *attempt,
            _ => None,
        }
    }

    pub const fn round(&self) -> u32 {
        match self {
            Self::Running { round, .. }
            | Self::Verifying { round, .. }
            | Self::Waiting { round, .. }
            | Self::Interrupted { round, .. }
            | Self::Done { round }
            | Self::Blocked { round, .. } => *round,
            _ => 0,
        }
    }

    pub fn session(&self) -> Option<&str> {
        match self {
            Self::Running { session, .. }
            | Self::Waiting { session, .. }
            | Self::Blocked { session, .. } => session.as_deref(),
            Self::Verifying { session, .. } | Self::Interrupted { session, .. } => Some(session),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail { reason: Reason, tail: String },
    Unrunnable { reason: Reason },
    Unapproved { reason: Reason },
    Person,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Finished,
    Cut,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Start {
        attempt: u64,
        person: bool,
        held: Option<String>,
        pending: bool,
    },
    Opened {
        attempt: u64,
        session: String,
    },
    Idle {
        attempt: u64,
        outcome: Ending,
        detail: Option<String>,
        held: Option<String>,
        answered: bool,
    },
    Checked {
        attempt: u64,
        rounds: u32,
        outcome: Outcome,
    },
    Failed {
        attempt: u64,
        reason: Reason,
    },
    Retry {
        attempt: u64,
        held: Option<String>,
    },
    Finish,
    Cancel,
    Recover {
        attempt: u64,
        pending: bool,
        held: Option<String>,
    },
    Followed {
        attempt: u64,
        outcome: Ending,
        detail: Option<String>,
        held: Option<String>,
        paused: bool,
        question: String,
        stale: bool,
    },
    PermissionAsked {
        attempt: u64,
    },
    PermissionReplied {
        attempt: u64,
    },
}

impl Event {
    const fn result_attempt(&self) -> Option<u64> {
        match self {
            Self::Opened { attempt, .. }
            | Self::Idle { attempt, .. }
            | Self::Checked { attempt, .. }
            | Self::Failed { attempt, .. }
            | Self::PermissionAsked { attempt }
            | Self::PermissionReplied { attempt } => Some(*attempt),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Milestone {
    Done,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Open {
        attempt: u64,
    },
    Prompt {
        attempt: u64,
        text: String,
    },
    Wait {
        attempt: u64,
    },
    Follow {
        attempt: u64,
        question: String,
        stale: bool,
    },
    Verify {
        attempt: u64,
        round: u32,
    },
    Notify(Milestone),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    pub state: State,
    pub effects: Vec<Effect>,
}
