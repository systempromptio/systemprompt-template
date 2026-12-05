//! A plan read from its folder as the panel's summary and detail.

use systemprompt_device_members::routines::DecisionFile;
use systemprompt_device_members::routines::plans::{
    DecisionFront, DecisionStatus, PhaseStatus, PlanFacts, PlanLevel, PlanState, plan_state,
};
use systemprompt_ui_views::plans::{
    PlanCheck, PlanDecision, PlanDecisionStatus, PlanDetail, PlanDockQuestion, PlanExecutor,
    PlanLevel as Level, PlanOption, PlanStanding, PlanStep, PlanStepStatus, PlanSummary,
};
use systemprompt_ui_views::transcript::RowRef;

use super::files::PlanRead;

const fn standing_of(state: PlanState) -> PlanStanding {
    match state {
        PlanState::Draft => PlanStanding::Draft,
        PlanState::Cancelled => PlanStanding::Cancelled,
        PlanState::Finished => PlanStanding::Finished,
        PlanState::Blocked => PlanStanding::Blocked,
        PlanState::Waiting => PlanStanding::Waiting,
        PlanState::Running => PlanStanding::Running,
        PlanState::Paused => PlanStanding::Paused,
        PlanState::Active => PlanStanding::Active,
    }
}

const fn status_of(status: PhaseStatus) -> PlanStepStatus {
    match status {
        PhaseStatus::Pending => PlanStepStatus::Pending,
        PhaseStatus::Running => PlanStepStatus::Running,
        PhaseStatus::Verifying => PlanStepStatus::Verifying,
        PhaseStatus::Waiting => PlanStepStatus::Waiting,
        PhaseStatus::Person => PlanStepStatus::Person,
        PhaseStatus::Interrupted => PlanStepStatus::Interrupted,
        PhaseStatus::Done => PlanStepStatus::Done,
        PhaseStatus::Blocked => PlanStepStatus::Blocked,
        PhaseStatus::Cancelled => PlanStepStatus::Cancelled,
        PhaseStatus::Skipped => PlanStepStatus::Skipped,
    }
}

#[must_use]
pub(super) fn key_of(read: &PlanRead) -> RowRef {
    RowRef(
        read.dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned(),
    )
}

#[must_use]
pub fn summary_of(read: &PlanRead) -> PlanSummary {
    let phases: Vec<(String, PhaseStatus)> = read
        .phases
        .iter()
        .map(|p| (p.id.clone(), p.status))
        .collect();
    let decisions: Vec<DecisionFront> = read.decisions.iter().map(|d| d.front.clone()).collect();
    let state = plan_state(PlanFacts {
        front: &read.front,
        phases: &phases,
        decisions: &decisions,
    });
    let pending = decisions
        .iter()
        .filter(|d| d.status == DecisionStatus::Pending)
        .count();
    let blocked = read
        .phases
        .iter()
        .find(|p| p.status == PhaseStatus::Blocked)
        .map(|p| p.title.clone());
    PlanSummary {
        dir: key_of(read),
        title: read.front.title.clone(),
        standing: standing_of(state),
        done: u32::try_from(phases.iter().filter(|(_, s)| s.ended()).count()).unwrap_or(u32::MAX),
        total: u32::try_from(phases.len()).unwrap_or(u32::MAX),
        to_decide: u32::try_from(pending).unwrap_or(u32::MAX),
        blocked,
    }
}

#[must_use]
pub fn detail_of(read: &PlanRead) -> PlanDetail {
    let steps = read
        .phases
        .iter()
        .map(|phase| PlanStep {
            id: RowRef(phase.id.clone()),
            number: phase.id.split('-').next().unwrap_or_default().to_owned(),
            title: phase.title.clone(),
            status: status_of(phase.status),
            executor: PlanExecutor::Here,
            check: PlanCheck::Unchecked,
            round: None,
            why: None,
            minutes: None,
            files: 0,
            needs_ok: false,
        })
        .collect();
    PlanDetail {
        summary: summary_of(read),
        goal: read.goal.clone(),
        level: match read.front.level {
            PlanLevel::Simple => Level::Simple,
            PlanLevel::Medio => Level::Medium,
            PlanLevel::Alto => Level::High,
        },
        by_ai: read.front.created_by != "user",
        steps,
        decisions: read.decisions.iter().map(decision_of).collect(),
        activity: Vec::new(),
    }
}

const fn decision_status(status: DecisionStatus) -> PlanDecisionStatus {
    match status {
        DecisionStatus::Pending => PlanDecisionStatus::Pending,
        DecisionStatus::Answered => PlanDecisionStatus::Answered,
        DecisionStatus::Decided => PlanDecisionStatus::Decided,
        DecisionStatus::Validated => PlanDecisionStatus::Validated,
        DecisionStatus::Superseded => PlanDecisionStatus::Superseded,
    }
}

fn options_of(front: &DecisionFront) -> Vec<PlanOption> {
    front
        .options
        .iter()
        .map(|option| PlanOption {
            label: option.label.clone(),
            detail: option.detail.clone(),
        })
        .collect()
}

#[must_use]
pub(super) fn decision_of(file: &DecisionFile) -> PlanDecision {
    let front = &file.front;
    PlanDecision {
        id: RowRef(file.file.clone()),
        question: front.question.clone(),
        status: decision_status(front.status),
        options: options_of(front),
        to: front.to.clone(),
        blocks: front.blocks.clone(),
        answer: front.answer.clone(),
    }
}

// Why: the dock asks the plan's pending decisions one at a time, keyed by
// the plan's folder and the decision's file.
#[must_use]
pub(super) fn asked_of(read: &PlanRead, file: &DecisionFile) -> PlanDockQuestion {
    let front = &file.front;
    PlanDockQuestion {
        key: RowRef(format!("{}/{}", key_of(read).0, file.file)),
        plan: read.front.title.clone(),
        question: front.question.clone(),
        to: front.to.clone(),
        blocks: front.blocks.clone(),
        options: options_of(front),
        file: format!("decisions/{}", file.file),
    }
}
