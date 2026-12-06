//! What running a plan adds to a phase: the models a retry offers, why a
//! phase waits, the presses its status allows, and the files each phase
//! changed with the plan file opened in the viewer.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::PlanWords as W;
use super::{
    PlanExecutor, PlanStanding, PlanStep, PlanStepStatus, PlansPanelIntent as I, PlansPanelModel,
};
use crate::transcript::RowRef;

/// The models a retry can run a phase with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanModel {
    Haiku,
    Sonnet,
    Opus,
}

impl PlanModel {
    pub const ALL: [Self; 3] = [Self::Haiku, Self::Sonnet, Self::Opus];

    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|model| name.contains(model.as_str()))
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Haiku => "haiku",
            Self::Sonnet => "sonnet",
            Self::Opus => "opus",
        }
    }
}

/// Why a phase waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanWait {
    Decision { question: String },
    Answered { question: String },
    Check { detail: String },
    Approval,
    OtherPlan,
}

/// One file a phase changed, with the lines counted when they were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanChangedFile {
    pub path: String,
    pub added: Option<u64>,
    pub removed: Option<u64>,
}

/// One phase's changed files and its result, when it wrote one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPhaseChanges {
    pub id: RowRef,
    pub number: String,
    pub title: String,
    pub files: Vec<PlanChangedFile>,
    pub result: Option<String>,
}

/// A plan file open in the viewer; `text` is `None` when it could not be
/// read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFileView {
    pub name: RowRef,
    pub text: Option<String>,
}

pub(super) const fn model_word(model: PlanModel) -> W {
    match model {
        PlanModel::Haiku => W::ModelHaiku,
        PlanModel::Sonnet => W::ModelSonnet,
        PlanModel::Opus => W::ModelOpus,
    }
}

// Why: the model picked for this phase, else the one it ran with, else
// Sonnet, the middle of the three.
#[must_use]
pub fn chosen_model(model: &PlansPanelModel, step: &PlanStep) -> PlanModel {
    if let Some((_, picked)) = model.picks.iter().find(|(id, _)| *id == step.id) {
        return *picked;
    }
    match &step.executor {
        PlanExecutor::Agent { model } => PlanModel::of(model).unwrap_or(PlanModel::Sonnet),
        PlanExecutor::Here | PlanExecutor::Person { .. } => PlanModel::Sonnet,
    }
}

// Why: which presses a phase offers, from its status, why it waits and its
// plan's standing, as `DynWork`'s phase actions decide them.
#[must_use]
pub fn step_actions(step: &PlanStep, standing: PlanStanding) -> Vec<I> {
    use PlanStepStatus as P;
    if matches!(
        standing,
        PlanStanding::Draft | PlanStanding::Cancelled | PlanStanding::Finished
    ) {
        return Vec::new();
    }
    let id = step.id.clone();
    let mut out = Vec::new();
    if step.needs_ok {
        out.push(I::ApproveStep(id.clone()));
    }
    match (step.status, &step.wait) {
        (P::Pending | P::Interrupted, _) | (P::Waiting, Some(PlanWait::Answered { .. })) => {
            out.push(I::RunStep(id.clone()));
        },
        (P::Blocked, _) | (P::Waiting, Some(PlanWait::Check { .. })) => {
            out.push(I::RetryStep(id.clone()));
        },
        (P::Waiting, Some(PlanWait::Approval)) if !step.needs_ok => {
            out.push(I::ApproveStep(id.clone()));
        },
        (P::Person, _) => out.push(I::MarkDone(id.clone())),
        _ => {},
    }
    if !step.status.ended() {
        out.push(I::CancelStep(id));
    }
    out
}

pub(super) fn wait_words(step: &PlanStep, runner: bool, l: Locale) -> Option<String> {
    let said = match (&step.wait, step.status) {
        (Some(PlanWait::Decision { question }), _) => {
            W::WaitDecision.say(l, &[("question", question.as_str())])
        },
        (Some(PlanWait::Answered { .. }), _) => W::WaitAnswered.text(l).to_owned(),
        (Some(PlanWait::Check { detail }), _) => {
            W::WaitCheck.say(l, &[("detail", detail.as_str())])
        },
        (Some(PlanWait::Approval), _) => W::WaitApproval.text(l).to_owned(),
        (Some(PlanWait::OtherPlan), _) => W::WaitOtherPlan.text(l).to_owned(),
        (None, PlanStepStatus::Pending | PlanStepStatus::Interrupted) if !runner => {
            W::WaitNoRunner.text(l).to_owned()
        },
        (None, _) => return None,
    };
    Some(said)
}
