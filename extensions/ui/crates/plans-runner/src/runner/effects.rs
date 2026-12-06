//! How the runner carries out a transition: it writes the phase's place to
//! `phase.md` and its activity, then turns each effect into work through
//! the `RunExecutor`.
//!
//! Work runs in the runner's own set and comes back as [`Work`].

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use systemprompt_device_members::routines::plans::{Activity, PhaseStatus};
use systemprompt_device_members::routines::{ExecOrigin, ExecRef, ExecStart, RunPlace};

use super::brief::{model_of, phase_brief, title};
use super::drive::{Drive, Work};
use crate::decisions::held_question;
use crate::files::{root, snapshot};
use crate::handle::{ChangeKind, PlanChange, PlanRunMode, PlansError};
use crate::machine::{Effect, Ending, Event, Milestone, State, to_disk, transition};
use crate::now;
use crate::reason::{Reason, code};
use crate::store::{BLOCKED_MARK, append_activity, append_result, read_plan, update_phase};
use crate::verify::project_of;

impl Drive {
    pub(crate) fn project(&self, dir: &Path) -> PathBuf {
        project_of(dir, &self.plans).unwrap_or_else(|| dir.to_path_buf())
    }

    pub(crate) fn dispatch(&mut self, dir: &Path, event: Event) {
        let mut queue = VecDeque::from([event]);
        while let Some(event) = queue.pop_front() {
            let Some(live) = self.live.get_mut(dir) else {
                return;
            };
            let next = transition(&live.state, &event);
            if next.state == live.state && next.effects.is_empty() {
                continue;
            }
            live.state = next.state;
            let phase = live.phase.clone();
            self.persist(dir, &phase);
            for effect in next.effects {
                if let Some(event) = self.perform(dir, &phase, effect) {
                    queue.push_back(event);
                }
            }
        }
        let Some(live) = self.live.get(dir) else {
            return;
        };
        match live.state {
            State::Done { .. } if self.stops_here(dir) => {
                let phase = live.phase.clone();
                self.stepped(dir, &phase);
            },
            State::Done { .. } => {
                let (mode, model) = (live.mode, live.model.clone());
                self.live.remove(dir);
                self.begin(dir, mode, model, false);
            },
            State::Cancelled => self.end(dir),
            _ => {},
        }
    }

    pub(crate) fn persist(&self, dir: &Path, phase: &str) {
        let Some(live) = self.live.get(dir) else {
            return;
        };
        let place = to_disk(&live.state);
        let at = now();
        let written = update_phase(self.handle.locks(), dir, phase, |front| {
            front.status = Some(place.status);
            front.round = place.round;
            front.session.clone_from(&place.session);
            if place.status == PhaseStatus::Running && front.started.is_none() {
                front.started = Some(at.clone());
            }
            if place.status.ended() {
                front.ended = Some(at.clone());
            }
        });
        if let Err(error) = written {
            tracing::warn!(%error, "a phase's place could not be written");
        }
        let message = match &live.state {
            State::Blocked { reason, .. }
            | State::Waiting {
                message: Some(reason),
                ..
            } => Some(reason.activity()),
            _ => None,
        };
        let activity = Activity {
            at,
            who: "runner".to_owned(),
            what: format!(
                "phase.{}",
                serde_json::to_value(place.status)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_owned))
                    .unwrap_or_default()
            ),
            reference: Some(phase.to_owned()),
            message,
        };
        if let Err(error) = append_activity(self.handle.locks(), dir, &activity) {
            tracing::warn!(%error, "a phase's activity could not be written");
        }
        self.handle.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: Some(phase.to_owned()),
            kind: ChangeKind::Phase(place.status),
        });
    }

    fn perform(&mut self, dir: &Path, phase: &str, effect: Effect) -> Option<Event> {
        match effect {
            Effect::Open { attempt } => self.open(dir, phase, attempt, None),
            Effect::Prompt { attempt, text } => self.open(dir, phase, attempt, Some(&text)),
            // Why: a session lost with a restart is not followed again; the
            // phase resumes as one that was cut short.
            Effect::Wait { attempt } => {
                let lost = self.live.get(dir).is_some_and(|live| live.exec.is_none());
                return lost.then_some(Event::Idle {
                    attempt,
                    outcome: Ending::Cut,
                    detail: None,
                    held: None,
                    answered: false,
                });
            },
            Effect::Follow {
                attempt,
                question,
                stale,
            } => {
                let plan = match read_plan(dir) {
                    Ok(plan) => plan,
                    Err(error) => {
                        let reason = Reason::code(code::STORE).with("kind", error.kind.code());
                        self.refuse(dir, Some(phase), reason);
                        return None;
                    },
                };
                let held = held_question(&plan, phase);
                let paused = plan.front.paused == Some(true);
                return Some(Event::Followed {
                    attempt,
                    outcome: Ending::Cut,
                    detail: None,
                    held,
                    paused,
                    question,
                    stale,
                });
            },
            Effect::Verify { attempt, round } => self.check(dir, phase, attempt, round),
            Effect::Notify(milestone) => self.notify(dir, phase, milestone),
        }
        None
    }

    pub(crate) fn notify(&self, dir: &Path, phase: &str, milestone: Milestone) {
        if let (Milestone::Blocked, Some(State::Blocked { reason, .. })) =
            (milestone, self.live.get(dir).map(|live| &live.state))
            && let Err(error) = append_result(
                self.handle.locks(),
                dir,
                phase,
                &reason.for_model(),
                BLOCKED_MARK,
            )
        {
            tracing::warn!(%error, "a blocked phase's reason could not be written");
        }
        self.handle.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: Some(phase.to_owned()),
            kind: ChangeKind::Milestone(milestone),
        });
    }

    fn open(&mut self, dir: &Path, phase: &str, attempt: u64, prompt: Option<&str>) {
        let Some(executor) = self.handle.executor() else {
            self.refuse(dir, Some(phase), Reason::code(code::NO_ENGINE));
            return;
        };
        let Ok(plan) = read_plan(dir) else { return };
        let Some(own) = plan.phase(phase) else { return };
        let project = self.project(dir);
        let Some(live) = self.live.get_mut(dir) else {
            return;
        };
        if live.before.is_none() {
            live.before = Some(snapshot(&root(&project)));
        }
        let place = match live.mode {
            PlanRunMode::Farm => RunPlace::Farm,
            PlanRunMode::Local => RunPlace::Local,
        };
        let resume = match (&live.exec, place) {
            (Some(exec @ ExecRef::Farm(_)), RunPlace::Farm) if prompt.is_some() => {
                Some(exec.clone())
            },
            _ => None,
        };
        let start = ExecStart {
            place,
            directory: project.clone(),
            text: phase_brief(&plan, own, &project, prompt),
            agent: own.front.agent.clone(),
            model: live
                .model
                .clone()
                .or_else(|| model_of(own.front.executor).map(str::to_owned)),
            title: title(&plan, phase),
            origin: Some(ExecOrigin {
                plan: plan.front.id.clone(),
                phase: Some(own.id.clone()),
            }),
            resume,
        };
        let dir = dir.to_path_buf();
        self.work.spawn(async move {
            let result = match executor.available(start.place).await {
                Ok(()) => executor
                    .start(start)
                    .await
                    .map_err(|error| refusal(&PlansError::of(error))),
                Err(error) => Err(refusal(&PlansError::of(error))),
            };
            Work::Opened {
                dir,
                attempt,
                result,
            }
        });
    }
}

pub(crate) fn refusal(error: &PlansError) -> Reason {
    match error {
        PlansError::Executor(source) => {
            Reason::code(error.code()).caused(Reason::plain(&source.to_string()))
        },
        other => Reason::code(other.code()),
    }
}

pub(crate) fn exec_text(exec: &ExecRef) -> String {
    match exec {
        ExecRef::Local(session) => session.to_string(),
        ExecRef::Farm(run) => run.to_string(),
        ExecRef::Remote(context) => context.to_string(),
    }
}
