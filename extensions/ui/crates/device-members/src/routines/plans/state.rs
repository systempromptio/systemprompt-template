//! The state of a plan from its facts, and the changes a person makes to
//! `plan.md`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use super::{DecisionFront, DecisionStatus, PhaseStatus, PlanFront, PlanState};

/// The facts a plan's state is derived from: its front, each phase's id and
/// status, its decisions.
#[derive(Debug, Clone, Copy)]
pub struct PlanFacts<'a> {
    pub front: &'a PlanFront,
    pub phases: &'a [(String, PhaseStatus)],
    pub decisions: &'a [DecisionFront],
}

/// Why a change to a plan's front was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PlanChangeError {
    #[error("the plan was cancelled")]
    Cancelled,
    #[error("the plan is already active")]
    Active,
    #[error("the plan is still a draft")]
    Draft,
}

pub fn plan_state(facts: PlanFacts<'_>) -> PlanState {
    let front = facts.front;
    if front.cancelled == Some(true) {
        return PlanState::Cancelled;
    }
    if !front.is_activated() {
        return PlanState::Draft;
    }
    let phases = facts.phases;
    let undecided = facts
        .decisions
        .iter()
        .any(|decision| decision.status == DecisionStatus::Pending);
    if !phases.is_empty() && !undecided && phases.iter().all(|(_, status)| status.ended()) {
        return PlanState::Finished;
    }
    if phases
        .iter()
        .any(|(_, status)| *status == PhaseStatus::Blocked)
    {
        return PlanState::Blocked;
    }
    let held = facts.decisions.iter().any(|decision| {
        decision.status == DecisionStatus::Pending
            && decision.blocks.as_ref().is_some_and(|blocks| {
                phases
                    .iter()
                    .any(|(id, status)| id == blocks && !status.ended())
            })
    });
    let person = phases
        .iter()
        .any(|(_, status)| matches!(status, PhaseStatus::Waiting | PhaseStatus::Person));
    if held || person {
        return PlanState::Waiting;
    }
    if phases
        .iter()
        .any(|(_, status)| matches!(status, PhaseStatus::Running | PhaseStatus::Verifying))
    {
        return PlanState::Running;
    }
    if front.paused == Some(true) {
        return PlanState::Paused;
    }
    PlanState::Active
}

impl PlanFront {
    pub fn is_activated(&self) -> bool {
        self.activated.as_deref().is_some_and(|at| !at.is_empty())
    }

    pub fn activate(&mut self, by: &str, at: &str) -> Result<(), PlanChangeError> {
        self.open()?;
        if self.is_activated() {
            return Err(PlanChangeError::Active);
        }
        self.activated = Some(at.to_owned());
        self.activated_by = Some(by.to_owned());
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), PlanChangeError> {
        self.running()?;
        self.paused = Some(true);
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), PlanChangeError> {
        self.running()?;
        self.paused = None;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), PlanChangeError> {
        self.open()?;
        self.cancelled = Some(true);
        Ok(())
    }

    const fn open(&self) -> Result<(), PlanChangeError> {
        match self.cancelled {
            Some(true) => Err(PlanChangeError::Cancelled),
            _ => Ok(()),
        }
    }

    fn running(&self) -> Result<(), PlanChangeError> {
        self.open()?;
        if !self.is_activated() {
            return Err(PlanChangeError::Draft);
        }
        Ok(())
    }
}
