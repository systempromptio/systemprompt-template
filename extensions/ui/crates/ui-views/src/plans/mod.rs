//! A conversation's plans: the plans panel in the working pane and the
//! plans dock over the composer.
//!
//! A plan is a goal cut into phases, each done by a subagent, by the
//! conversation's model in its own session, or by a person, and checked by a
//! command, by the AI or by a person; decisions hold phases until they are
//! answered. The panel lists the conversation's plans and opens one: its
//! state and banner, Activate or Ask for changes on a draft, Run all, Run the
//! next phase, Pause and Cancel, then Phases, Decisions and Activity. The
//! dock asks one pending decision at a time, with its options, an answer of
//! the person's own, Send and Later.
//!
//! The host maps core's plan types onto these models; a press hands it an
//! intent and changes nothing here.

mod bindings;
mod decisions;
mod dock;
mod look;
mod panel;
mod plan;
mod steps;
mod words;

pub use bindings::{plan_dock_bindings_in, plans_panel_bindings_in};
pub use dock::{PLAN_DOCK_KEY, PlanDockHost, plan_dock};
pub use panel::{PLANS_PANEL_KEY, plans_panel};

use systemprompt_models::session::time::Ago;
use systemprompt_ui_components::locale::Locale;

use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// Where a plan stands, derived from its phases and decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanStanding {
    Draft,
    Cancelled,
    Finished,
    Blocked,
    Waiting,
    Running,
    Paused,
    Active,
}

/// Where one phase stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanStepStatus {
    Pending,
    Running,
    Verifying,
    Waiting,
    Person,
    Interrupted,
    Done,
    Blocked,
    Cancelled,
    Skipped,
}

impl PlanStepStatus {
    #[must_use]
    pub const fn ended(self) -> bool {
        matches!(self, Self::Done | Self::Cancelled | Self::Skipped)
    }
}

/// Who does a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanExecutor {
    Agent { model: String },
    Here,
    Person { name: Option<String> },
}

/// How a phase is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanCheck {
    Command { run: String },
    Ai,
    Person,
    Unchecked,
}

/// One phase of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub id: RowRef,
    pub number: String,
    pub title: String,
    pub status: PlanStepStatus,
    pub executor: PlanExecutor,
    pub check: PlanCheck,
    pub round: Option<(u32, u32)>,
    pub why: Option<String>,
    pub minutes: Option<u64>,
    pub files: u32,
    pub needs_ok: bool,
}

/// Where a decision stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanDecisionStatus {
    Pending,
    Answered,
    Decided,
    Validated,
    Superseded,
}

/// One option a decision offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanOption {
    pub label: String,
    pub detail: Option<String>,
}

/// One decision of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDecision {
    pub id: RowRef,
    pub question: String,
    pub status: PlanDecisionStatus,
    pub options: Vec<PlanOption>,
    pub to: Option<String>,
    pub blocks: Option<String>,
    pub answer: Option<String>,
}

/// What happened in a plan, as its activity line says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanEvent {
    Step {
        number: String,
        status: PlanStepStatus,
    },
    Asked {
        question: String,
    },
    Decided {
        question: String,
    },
    Answered {
        question: String,
    },
}

/// One line of a plan's activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanActivityLine {
    pub at: Ago,
    pub who: String,
    pub event: PlanEvent,
}

/// How demanding the planner judged a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanLevel {
    Simple,
    Medium,
    High,
}

/// One plan as a row of the panel's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSummary {
    pub dir: RowRef,
    pub title: String,
    pub standing: PlanStanding,
    pub done: u32,
    pub total: u32,
    pub to_decide: u32,
    pub blocked: Option<String>,
}

/// One plan opened in the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDetail {
    pub summary: PlanSummary,
    pub goal: String,
    pub level: PlanLevel,
    pub by_ai: bool,
    pub steps: Vec<PlanStep>,
    pub decisions: Vec<PlanDecision>,
    pub activity: Vec<PlanActivityLine>,
}

/// The opened plan's sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlanTab {
    #[default]
    Phases,
    Decisions,
    Activity,
}

impl PlanTab {
    pub const ALL: [Self; 3] = [Self::Phases, Self::Decisions, Self::Activity];
}

/// The plans panel's state; `open` is the plan shown, when one is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlansPanelModel {
    pub load: PageLoad,
    pub plans: Vec<PlanSummary>,
    pub open: Option<PlanDetail>,
    pub tab: PlanTab,
    pub busy: bool,
    pub fault: Option<String>,
    // Why: whether the host has a plan runner; without one, running a phase
    // and revising a plan are drawn as not offered, with the reason.
    pub runner: bool,
    pub locale: Locale,
}

impl PlansPanelIntent {
    #[must_use]
    pub const fn needs_runner(&self) -> bool {
        matches!(
            self,
            Self::Revise
                | Self::RunAll
                | Self::RunNext
                | Self::RunStep(_)
                | Self::RetryStep(_)
                | Self::ApproveStep(_)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlansPanelIntent {
    Open(RowRef),
    Back,
    Tab(PlanTab),
    Activate,
    Revise,
    RunAll,
    RunNext,
    Pause,
    CancelPlan,
    RunStep(RowRef),
    RetryStep(RowRef),
    ApproveStep(RowRef),
    MarkDone(RowRef),
    CancelStep(RowRef),
    Answer(RowRef),
    Refresh,
    AskAccess,
}

/// The decision the dock asks, with its plan's title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDockQuestion {
    pub key: RowRef,
    pub plan: String,
    pub question: String,
    pub to: Option<String>,
    pub blocks: Option<String>,
    pub options: Vec<PlanOption>,
    pub file: String,
}

/// Sending an answer: one at a time, a failure kept until another try.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PlanAnswerState {
    #[default]
    Idle,
    Sending,
    Failed {
        reason: String,
    },
}

/// The plans dock's state: the decision shown and how many more wait.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanDockModel {
    pub current: Option<PlanDockQuestion>,
    pub more: usize,
    pub answer: PlanAnswerState,
    pub locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanDockIntent {
    Pick(usize),
    Send,
    Later,
}
