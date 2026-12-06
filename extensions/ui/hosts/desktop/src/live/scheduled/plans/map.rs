//! A plan read from its folder as the panel's summary and detail.

use systemprompt_device_members::routines::DecisionFile;
use systemprompt_device_members::routines::plans::{
    DecisionFront, DecisionStatus, PhaseStatus, PlanFacts, PlanLevel, PlanState, plan_state,
};
use systemprompt_ui_views::plans::{
    PlanChangedFile, PlanCheck, PlanDecision, PlanDecisionStatus, PlanDetail, PlanDockQuestion,
    PlanExecutor, PlanLevel as Level, PlanOption, PlanPhaseChanges, PlanStanding, PlanStep,
    PlanStepStatus, PlanSummary, PlanWait,
};
use systemprompt_ui_views::transcript::RowRef;

use super::files::{PhaseRead, PlanRead};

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

fn number_of(phase: &PhaseRead) -> String {
    phase.id.split('-').next().unwrap_or_default().to_owned()
}

fn executor_of(phase: &PhaseRead) -> PlanExecutor {
    match phase.executor.as_deref() {
        Some("person") => PlanExecutor::Person { name: None },
        Some("here") | None => PlanExecutor::Here,
        Some(model) => PlanExecutor::Agent {
            model: model.to_owned(),
        },
    }
}

// Why: a decision names the phase it holds by its folder or its number.
fn holds(file: &DecisionFile, phase: &PhaseRead) -> bool {
    file.front
        .blocks
        .as_deref()
        .is_some_and(|b| b == phase.id || b == number_of(phase))
}

// Why: why a phase waits, from what the files say: a pending decision that
// holds it, one answered that no run took up again, or another plan of the
// conversation running while it is next.
fn wait_of(read: &PlanRead, phase: &PhaseRead, other_running: bool) -> Option<PlanWait> {
    let held = |status: DecisionStatus| {
        read.decisions
            .iter()
            .find(|file| file.front.status == status && holds(file, phase))
            .map(|file| file.front.question.clone())
    };
    match phase.status {
        PhaseStatus::Waiting => held(DecisionStatus::Pending)
            .map(|question| PlanWait::Decision { question })
            .or_else(|| {
                held(DecisionStatus::Answered).map(|question| PlanWait::Answered { question })
            }),
        PhaseStatus::Pending if other_running => Some(PlanWait::OtherPlan),
        _ => None,
    }
}

fn step_of(read: &PlanRead, phase: &PhaseRead, other_running: bool) -> PlanStep {
    PlanStep {
        id: RowRef(phase.id.clone()),
        number: number_of(phase),
        title: phase.title.clone(),
        status: status_of(phase.status),
        executor: executor_of(phase),
        check: PlanCheck::Unchecked,
        round: phase.round,
        rounds: phase.rounds,
        wait: wait_of(read, phase, other_running),
        why: None,
        minutes: phase.minutes,
        files: u32::try_from(phase.files.len()).unwrap_or(u32::MAX),
        needs_ok: false,
    }
}

fn changes_of(phase: &PhaseRead) -> PlanPhaseChanges {
    PlanPhaseChanges {
        id: RowRef(phase.id.clone()),
        number: number_of(phase),
        title: phase.title.clone(),
        files: phase
            .files
            .iter()
            .map(|file| PlanChangedFile {
                path: file.path.replace('\\', "/"),
                added: file.add,
                removed: file.del,
            })
            .collect(),
        result: phase.result.clone(),
    }
}

#[must_use]
pub fn detail_of(read: &PlanRead) -> PlanDetail {
    detail_among(read, false)
}

#[must_use]
pub fn detail_among(read: &PlanRead, other_running: bool) -> PlanDetail {
    let steps = read
        .phases
        .iter()
        .map(|phase| step_of(read, phase, other_running))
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
        changes: read.phases.iter().map(changes_of).collect(),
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
