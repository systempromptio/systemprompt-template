//! Conversation plans: what a plan keeps on disk and the state derived from it.
//!
//! A plan is a folder under a conversation's working folder, the host's
//! [`RoutinesConfig::plans_dir`](crate::routines::config::RoutinesConfig) then
//! `YYYY-MM-name/`: `plan.md`, `goal.md`, `phases/NN-name/phase.md` (with
//! `result.md` once done), `decisions/NNN-name.md` and `activity.jsonl`. Every
//! markdown file opens with YAML frontmatter ([`split_front`]) the types here
//! read; the state of a plan is never stored, [`plan_state`] derives it.
//! Activating, pausing and cancelling change only `plan.md`'s front
//! ([`PlanFront::activate`] and the rest).
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod contract;
mod front;
mod state;

pub use contract::{
    Activity, ActivityMessage, DecisionFront, DecisionHow, DecisionOption, DecisionOrigin,
    DecisionStatus, Executor, FileChange, MessagePart, PhaseFront, PhaseStatus, PlanFront,
    PlanLevel, PlanState, Verify, VerifyKind,
};
pub use front::split_front;
pub use state::{PlanChangeError, PlanFacts, plan_state};
