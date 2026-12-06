//! What the plans panel asks of the plan runner, and what comes back from
//! it: a run, a retry with a model, a revision, a plan file read for the
//! viewer, the runner's answer and a plan it changed.

use std::path::PathBuf;
use std::sync::Arc;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::AccountStatus;
use systemprompt_device_members::routines::plans::DecisionStatus;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::plans::{PlanAnswerState, PlansPanelIntent as I, chosen_model};

use super::desk::PlansDesk;
use super::files::{PlanRead, PlansFault};
use super::map::asked_of;
use super::{PlanRunMode, PlansEffect};

// Why: the presses that change a plan; moving about the panel, picking a
// model and opening a file never wait for one.
pub(super) const fn acts(intent: &I) -> bool {
    !matches!(
        intent,
        I::Open(_)
            | I::Back
            | I::Tab(_)
            | I::Answer(_)
            | I::Refresh
            | I::AskAccess
            | I::PickModel(..)
            | I::View(_)
            | I::CloseView
            | I::Revise
            | I::ReviseClose
    )
}

// Why: the person an approval names: the signed-in account's user.
#[must_use]
pub fn signed_person(accounts: &AccountsSnapshot) -> Option<String> {
    accounts
        .active_account()
        .filter(|account| matches!(account.status, AccountStatus::SignedIn))
        .and_then(|account| account.user.clone())
}

impl PlansDesk {
    pub(super) fn with_dir(
        &mut self,
        make: impl FnOnce(PathBuf) -> PlansEffect,
    ) -> Vec<PlansEffect> {
        let Some(dir) = self.opened().map(|plan| plan.dir.clone()) else {
            return Vec::new();
        };
        self.panel.busy = true;
        self.panel.fault.clone_from(&self.runner_fault);
        self.panel.withheld = false;
        vec![make(dir)]
    }

    fn run(&mut self, mode: PlanRunMode) -> Vec<PlansEffect> {
        self.with_dir(|dir| PlansEffect::Run { dir, mode })
    }

    fn retry(&mut self, phase: String) -> Vec<PlansEffect> {
        let model = self
            .panel
            .open
            .as_ref()
            .and_then(|plan| plan.steps.iter().find(|step| step.id.0 == phase))
            .map(|step| chosen_model(&self.panel, step).as_str().to_owned());
        self.with_dir(|dir| PlansEffect::Retry { dir, phase, model })
    }

    pub(super) fn on_run(&mut self, intent: I) -> Vec<PlansEffect> {
        match intent {
            I::PickModel(id, model) => {
                self.panel.picks.retain(|(at, _)| *at != id);
                self.panel.picks.push((id, model));
                Vec::new()
            },
            I::View(name) => {
                let dir = self.opened().map(|plan| plan.dir.clone());
                dir.map(|dir| vec![PlansEffect::Read { dir, name: name.0 }])
                    .unwrap_or_default()
            },
            I::CloseView => {
                self.panel.viewer = None;
                Vec::new()
            },
            I::ReviseClose => {
                self.panel.revising = false;
                Vec::new()
            },
            // Why: a press the runner would carry out, with no runner, is
            // answered Withheld: the panel says why aloud.
            intent if intent.needs_runner() && !self.panel.runner => {
                self.panel.withheld = true;
                Vec::new()
            },
            I::Revise => {
                self.panel.revising = true;
                Vec::new()
            },
            I::ReviseSend => {
                let text = self.revise.text.trim().to_owned();
                if text.is_empty() {
                    return Vec::new();
                }
                self.with_dir(|dir| PlansEffect::Revise { dir, text })
            },
            I::RunAll => self.run(PlanRunMode::All),
            I::RunNext => self.run(PlanRunMode::Next),
            I::RunStep(phase) => self.run(PlanRunMode::From(phase.0)),
            I::RetryStep(phase) => self.retry(phase.0),
            // Why: an approval is recorded as the signed-in person's; with
            // no one signed in the press is answered Withheld.
            I::ApproveStep(_) => {
                if let Some(by) = self.person.clone() {
                    self.with_dir(|dir| PlansEffect::Approve { dir, by })
                } else {
                    self.panel.withheld = true;
                    Vec::new()
                }
            },
            _ => Vec::new(),
        }
    }

    pub(super) fn ran(&mut self, ran: Result<(), Arc<PlansFault>>) {
        let pressed = self.panel.pressing.take();
        match ran {
            Ok(()) if pressed == Some(I::ReviseSend) => {
                self.panel.revising = false;
                self.revise = TextEdit::default();
            },
            Ok(()) => {},
            Err(fault) => self.panel.fault = Some(fault.shown()),
        }
    }

    pub(super) fn faulted(&mut self, code: String) {
        self.panel.fault = Some(code.clone());
        self.runner_fault = Some(code);
    }

    pub(super) fn moved(&mut self, read: PlanRead) {
        match self.plans.iter_mut().find(|plan| plan.dir == read.dir) {
            Some(plan) => *plan = read,
            None => self.plans.push(read),
        }
        self.redraw();
    }

    // Why: the decision asked was answered elsewhere while an answer was on
    // its way or being written: it is not sent, and the dock says so.
    pub(super) fn stale(&mut self) {
        let Some(current) = self.dock.current.as_ref() else {
            return;
        };
        let still = self.plans.iter().any(|plan| {
            plan.decisions.iter().any(|file| {
                file.front.status == DecisionStatus::Pending
                    && asked_of(plan, file).key == current.key
            })
        });
        let writing =
            self.dock.answer == PlanAnswerState::Sending || !self.own.text.trim().is_empty();
        if !still && writing {
            self.dock.answer = PlanAnswerState::Stale;
        }
    }
}
