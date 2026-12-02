//! A plan read from its folder as the panel's summary and detail.

use systemprompt_routines::plans::{PhaseStatus, PlanFacts, PlanLevel, PlanState, plan_state};
use systemprompt_ui_views::plans::{
    PlanCheck, PlanDetail, PlanExecutor, PlanLevel as Level, PlanStanding, PlanStep,
    PlanStepStatus, PlanSummary,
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
    let state = plan_state(PlanFacts {
        front: &read.front,
        phases: &phases,
        decisions: &[],
    });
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
        to_decide: 0,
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
        decisions: Vec::new(),
        activity: Vec::new(),
    }
}
