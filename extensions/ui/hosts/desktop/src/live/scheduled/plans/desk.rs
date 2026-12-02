//! The plans views' state and what each press and each read does to it.

use std::path::PathBuf;

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::plans::{
    PlanDockIntent, PlanDockModel, PlanStanding, PlansPanelIntent, PlansPanelModel,
};
use systemprompt_ui_views::transcript::RowRef;

use super::files::PlanRead;
use super::map::{detail_of, key_of, summary_of};
use super::{PlanChange, PlansEffect, PlansEvent};

/// The plans panel and dock with the plans read from the working folder.
#[derive(Debug, Default)]
pub struct PlansDesk {
    pub panel: PlansPanelModel,
    pub dock: PlanDockModel,
    pub own: TextEdit,
    pub work: Option<PathBuf>,
    plans: Vec<PlanRead>,
    open: Option<RowRef>,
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

    fn opened(&self) -> Option<&PlanRead> {
        let open = self.open.as_ref()?;
        self.plans.iter().find(|plan| &key_of(plan) == open)
    }

    fn change(&mut self, change: PlanChange) -> Vec<PlansEffect> {
        let Some(dir) = self.opened().map(|plan| plan.dir.clone()) else {
            return Vec::new();
        };
        self.panel.busy = true;
        self.panel.fault = None;
        vec![PlansEffect::Change { dir, change }]
    }

    pub fn on_panel(&mut self, intent: PlansPanelIntent) -> Vec<PlansEffect> {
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
            // Why: running phases, revising and answering need the plan runner,
            // which core has not ported; the press changes nothing.
            PlansPanelIntent::Revise
            | PlansPanelIntent::RunAll
            | PlansPanelIntent::RunNext
            | PlansPanelIntent::RunStep(_)
            | PlansPanelIntent::RetryStep(_)
            | PlansPanelIntent::ApproveStep(_)
            | PlansPanelIntent::MarkDone(_)
            | PlansPanelIntent::CancelStep(_)
            | PlansPanelIntent::Answer(_)
            | PlansPanelIntent::AskAccess => Vec::new(),
        }
    }

    pub fn on_dock(&mut self, intent: PlanDockIntent) {
        if matches!(intent, PlanDockIntent::Later) {
            self.dock.current = None;
        }
    }

    fn redraw(&mut self) {
        self.panel.plans = self.plans.iter().map(summary_of).collect();
        self.panel.open = self.opened().map(detail_of);
        self.panel.load = if self.plans.is_empty() {
            PageLoad::Empty
        } else {
            PageLoad::Ready
        };
    }

    pub fn on_event(&mut self, event: PlansEvent) {
        self.panel.busy = false;
        match event {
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
                match self.plans.iter_mut().find(|plan| plan.dir == read.dir) {
                    Some(plan) => *plan = *read,
                    None => self.plans.push(*read),
                }
                self.redraw();
            },
            PlansEvent::Changed(Err(cause)) => self.panel.fault = Some(cause.to_string()),
        }
    }
}
