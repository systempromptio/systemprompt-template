//! The plans views' state and what each press and each read does to it.

use std::path::PathBuf;

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::plans::{
    PlanDockIntent, PlanDockModel, PlanStanding, PlansPanelIntent, PlansPanelModel,
};
use systemprompt_ui_views::transcript::RowRef;

use systemprompt_device_members::routines::DecisionFile;
use systemprompt_device_members::routines::plans::{DecisionStatus, PhaseStatus};
use systemprompt_ui_views::plans::{PlanAnswerState, PlanFileView};

use super::desk_run::acts;
use super::files::{PlanRead, PlansFault};
use super::map::{asked_of, detail_among, key_of, summary_of};
use super::{PlanChange, PlansEffect, PlansEvent};

/// The plans panel and dock with the plans read from the working folder.
#[derive(Debug, Default)]
pub struct PlansDesk {
    pub panel: PlansPanelModel,
    pub dock: PlanDockModel,
    pub own: TextEdit,
    pub revise: TextEdit,
    pub work: Option<PathBuf>,
    pub person: Option<String>,
    pub(super) plans: Vec<PlanRead>,
    pub(super) open: Option<RowRef>,
    // Why: the last answer sent, sent again by Try again after a failure.
    last: Option<(String, bool)>,
    // Why: the decisions put off with Later, asked again after the rest.
    later: Vec<RowRef>,
    pub(super) runner_fault: Option<String>,
}

impl PlansDesk {
    pub const fn set_locale(&mut self, locale: Locale) {
        self.panel.locale = locale;
        self.dock.locale = locale;
    }

    // Why: the panel follows the conversation's working folder.
    pub fn show(&mut self, work: PathBuf) -> Vec<PlansEffect> {
        self.work = Some(work.clone());
        self.panel.load = PageLoad::Loading;
        vec![PlansEffect::List(work)]
    }

    pub(super) fn opened(&self) -> Option<&PlanRead> {
        let open = self.open.as_ref()?;
        self.plans.iter().find(|plan| &key_of(plan) == open)
    }

    fn pending(&self) -> Vec<(&PlanRead, &DecisionFile)> {
        let mut found: Vec<(&PlanRead, &DecisionFile)> = self
            .plans
            .iter()
            .flat_map(|plan| plan.decisions.iter().map(move |file| (plan, file)))
            .filter(|(_, file)| file.front.status == DecisionStatus::Pending)
            .collect();
        found.sort_by_key(|(plan, file)| self.later.contains(&asked_of(plan, file).key));
        found
    }

    // Why: the dock asks one pending decision at a time; the one asked stays
    // until it is answered or put off.
    fn ask(&mut self) {
        let pending = self.pending();
        let kept = self.dock.current.as_ref().and_then(|current| {
            pending
                .iter()
                .find(|(plan, file)| asked_of(plan, file).key == current.key)
        });
        let next = kept
            .or_else(|| pending.first())
            .map(|(p, f)| asked_of(p, f));
        self.dock.more = pending.len().saturating_sub(usize::from(next.is_some()));
        self.dock.current = next;
    }

    fn answer(&mut self, answer: String, picked: bool) -> Vec<PlansEffect> {
        let Some(key) = self.dock.current.as_ref().map(|c| c.key.clone()) else {
            return Vec::new();
        };
        let found = self.pending().into_iter().find_map(|(plan, file)| {
            (asked_of(plan, file).key == key).then(|| (plan.dir.clone(), file.file.clone()))
        });
        let Some((dir, file)) = found else {
            return Vec::new();
        };
        self.dock.answer = PlanAnswerState::Sending;
        self.last = Some((answer.clone(), picked));
        let change = PlanChange::Answer {
            file,
            answer,
            picked,
        };
        vec![PlansEffect::Change { dir, change }]
    }

    fn bring(&mut self, decision: &RowRef) {
        let Some(plan) = self.opened() else {
            return;
        };
        let asked = plan
            .decisions
            .iter()
            .find(|file| file.file == decision.0)
            .map(|file| asked_of(plan, file));
        if let Some(asked) = asked {
            self.later.retain(|key| key != &asked.key);
            self.dock.current = Some(asked);
            self.dock.answer = PlanAnswerState::Idle;
            self.ask();
        }
    }

    fn mark(&mut self, phase: &RowRef, status: PhaseStatus) -> Vec<PlansEffect> {
        self.change(PlanChange::Phase {
            id: phase.0.clone(),
            status,
        })
    }

    fn change(&mut self, change: PlanChange) -> Vec<PlansEffect> {
        self.with_dir(|dir| PlansEffect::Change { dir, change })
    }

    // Why: one press at a time: a press of any action while another is
    // carried out is ignored, and the one carried out is drawn busy.
    pub fn on_panel(&mut self, intent: PlansPanelIntent) -> Vec<PlansEffect> {
        let acts = acts(&intent);
        if acts && self.panel.busy {
            return Vec::new();
        }
        let out = self.on_press(intent.clone());
        if acts && !out.is_empty() {
            self.panel.pressing = Some(intent);
        }
        out
    }

    fn on_press(&mut self, intent: PlansPanelIntent) -> Vec<PlansEffect> {
        match intent {
            PlansPanelIntent::Open(row) => {
                self.open = Some(row);
                self.redraw();
                Vec::new()
            },
            PlansPanelIntent::Back => {
                self.open = None;
                self.redraw();
                Vec::new()
            },
            PlansPanelIntent::Tab(tab) => {
                self.panel.tab = tab;
                Vec::new()
            },
            PlansPanelIntent::Activate => self.change(PlanChange::Activate),
            PlansPanelIntent::Pause => {
                let paused = self
                    .panel
                    .open
                    .as_ref()
                    .is_some_and(|open| open.summary.standing == PlanStanding::Paused);
                self.change(if paused {
                    PlanChange::Resume
                } else {
                    PlanChange::Pause
                })
            },
            PlansPanelIntent::CancelPlan => self.change(PlanChange::Cancel),
            PlansPanelIntent::Refresh => {
                self.work.clone().map(|w| self.show(w)).unwrap_or_default()
            },
            PlansPanelIntent::MarkDone(phase) => self.mark(&phase, PhaseStatus::Done),
            PlansPanelIntent::CancelStep(phase) => self.mark(&phase, PhaseStatus::Cancelled),
            PlansPanelIntent::Answer(decision) => {
                self.bring(&decision);
                Vec::new()
            },
            PlansPanelIntent::AskAccess => Vec::new(),
            other => self.on_run(other),
        }
    }

    pub fn on_dock(&mut self, intent: PlanDockIntent) -> Vec<PlansEffect> {
        match intent {
            PlanDockIntent::Pick(index) => {
                let picked = self
                    .dock
                    .current
                    .as_ref()
                    .and_then(|c| c.options.get(index))
                    .map(|option| option.label.clone());
                picked.map_or_else(Vec::new, |label| self.answer(label, true))
            },
            PlanDockIntent::Send => {
                let text = self.own.text.trim().to_owned();
                if text.is_empty() {
                    return Vec::new();
                }
                self.answer(text, false)
            },
            PlanDockIntent::Retry => match self.last.clone() {
                Some((answer, picked)) => self.answer(answer, picked),
                None => Vec::new(),
            },
            PlanDockIntent::Later => {
                if let Some(current) = self.dock.current.take() {
                    self.later.push(current.key);
                }
                self.dock.answer = PlanAnswerState::Idle;
                self.ask();
                Vec::new()
            },
        }
    }

    pub(super) fn redraw(&mut self) {
        self.panel.plans = self.plans.iter().map(summary_of).collect();
        let open = self.open.clone();
        let other_running =
            self.panel.plans.iter().any(|plan| {
                plan.standing == PlanStanding::Running && Some(&plan.dir) != open.as_ref()
            });
        self.panel.open = self.opened().map(|plan| detail_among(plan, other_running));
        self.stale();
        self.ask();
        self.panel.load = if self.plans.is_empty() {
            PageLoad::Empty
        } else {
            PageLoad::Ready
        };
    }

    pub fn on_event(&mut self, event: PlansEvent) {
        if matches!(
            event,
            PlansEvent::Listed(_) | PlansEvent::Changed(_) | PlansEvent::Ran(_)
        ) {
            self.panel.busy = false;
        }
        match event {
            PlansEvent::Ran(ran) => self.ran(ran),
            PlansEvent::Moved(read) => self.moved(*read),
            PlansEvent::Faulted(code) => self.faulted(code),
            PlansEvent::Read { name, text } => {
                self.panel.viewer = Some(PlanFileView {
                    name: RowRef(name),
                    text,
                });
            },
            PlansEvent::Listed(Ok(plans)) => {
                self.plans = plans;
                self.redraw();
            },
            PlansEvent::Listed(Err(cause)) => {
                self.panel.load = PageLoad::Failed {
                    cause: cause.to_string(),
                };
            },
            PlansEvent::Changed(Ok(read)) => {
                self.panel.pressing = None;
                if self.dock.answer == PlanAnswerState::Sending {
                    self.dock.answer = PlanAnswerState::Idle;
                    self.own = TextEdit::default();
                }
                match self.plans.iter_mut().find(|plan| plan.dir == read.dir) {
                    Some(plan) => *plan = *read,
                    None => self.plans.push(*read),
                }
                self.redraw();
            },
            PlansEvent::Changed(Err(cause)) if self.dock.answer == PlanAnswerState::Sending => {
                self.dock.answer = if matches!(*cause, PlansFault::Stale) {
                    PlanAnswerState::Stale
                } else {
                    PlanAnswerState::Failed {
                        reason: cause.to_string(),
                    }
                };
            },
            PlansEvent::Changed(Err(cause)) => {
                self.panel.pressing = None;
                self.panel.fault = Some(cause.to_string());
            },
        }
    }
}
