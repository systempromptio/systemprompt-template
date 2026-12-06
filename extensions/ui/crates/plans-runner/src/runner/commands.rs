//! What a person's command does to the plans the runner drives.

use std::path::Path;

use systemprompt_device_members::routines::plans::Activity;

use super::drive::{Drive, Live, next_phase};
use super::runs::RunEntry;
use crate::decisions::held_question;
use crate::handle::{ChangeKind, PlanChange, PlanRunMode, PlanRunScope, PlansCommand};
use crate::machine::{Event, from_disk};
use crate::now;
use crate::reason::{Reason, code};
use crate::store::{append_activity, read_plan};

impl Drive {
    pub(crate) fn command(&mut self, command: PlansCommand) {
        match command {
            PlansCommand::Run {
                dir,
                mode,
                scope,
                model,
            } => {
                let kept = self.runs.add_plan(RunEntry {
                    dir: dir.clone(),
                    mode,
                    model: model.clone(),
                    scope,
                });
                if let Err(error) = kept {
                    let reason = Reason::code(code::STORE).with("kind", error.kind());
                    self.refuse(&dir, None, reason);
                    return;
                }
                if !self.live.contains_key(&dir) {
                    self.begin(&dir, mode, model, false);
                }
            },
            PlansCommand::Retry { dir, phase, model } => self.retry(&dir, &phase, model),
            PlansCommand::Revise { dir, text } => self.revise(&dir, &text),
            PlansCommand::Answered { dir } => self.answered(&dir),
            PlansCommand::Finish { dir, phase } => {
                if self.take_up(&dir, &phase, None) {
                    self.dispatch(&dir, Event::Finish);
                }
            },
        }
    }

    // Why: a phase acted on while its plan is not driven is taken up from its
    // `phase.md`, as a run after a restart would.
    pub(crate) fn take_up(&mut self, dir: &Path, phase: &str, model: Option<String>) -> bool {
        if let Some(live) = self.live.get_mut(dir).filter(|live| live.phase == phase) {
            if model.is_some() {
                live.model = model;
            }
            return true;
        }
        let Ok(plan) = read_plan(dir) else {
            return false;
        };
        let Some(own) = plan.phase(phase) else {
            return false;
        };
        let front = &own.front;
        let mode = self
            .runs
            .entry(dir)
            .map_or(PlanRunMode::Local, |entry| entry.mode);
        let state = from_disk(front.status, front.round, front.session.clone(), None);
        self.live.insert(
            dir.to_path_buf(),
            Live {
                mode,
                model,
                phase: own.id.clone(),
                state,
                exec: None,
                before: None,
            },
        );
        true
    }

    // Why: a run of the next phase stops once that phase is done while
    // another is left; the plan waits on its next pending phase.
    pub(crate) fn stops_here(&self, dir: &Path) -> bool {
        let stepping = self
            .runs
            .entry(dir)
            .is_some_and(|entry| entry.scope == PlanRunScope::NextPhase);
        stepping && read_plan(dir).is_ok_and(|plan| next_phase(&plan).is_some())
    }

    pub(crate) fn stepped(&mut self, dir: &Path, phase: &str) {
        self.live.remove(dir);
        self.forget(dir);
        let activity = Activity {
            at: now(),
            who: "runner".to_owned(),
            what: "plan.stepped".to_owned(),
            reference: Some(phase.to_owned()),
            message: None,
        };
        if let Err(error) = append_activity(self.handle.locks(), dir, &activity) {
            tracing::warn!(%error, "a stepped plan's activity could not be written");
        }
        self.handle.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: Some(phase.to_owned()),
            kind: ChangeKind::Stepped,
        });
    }

    pub(crate) fn retry(&mut self, dir: &Path, phase: &str, model: Option<String>) {
        if !self.take_up(dir, phase, model) {
            return;
        }
        let held = read_plan(dir)
            .ok()
            .and_then(|plan| held_question(&plan, phase));
        let attempt = self.next_attempt();
        self.dispatch(dir, Event::Retry { attempt, held });
    }

    pub(crate) fn answered(&mut self, dir: &Path) {
        let Some(live) = self.live.get(dir) else {
            if let Some(entry) = self.runs.entry(dir) {
                self.begin(dir, entry.mode, entry.model, true);
            }
            return;
        };
        let phase = live.phase.clone();
        let held = read_plan(dir)
            .ok()
            .and_then(|plan| held_question(&plan, &phase));
        let attempt = self.next_attempt();
        self.dispatch(
            dir,
            Event::Start {
                attempt,
                person: false,
                held,
                pending: false,
            },
        );
    }
}
