//! The longer work a phase asks for: its check, the files it changed, a
//! `here` phase sent to its conversation, and a revision of the plan.

use std::path::Path;
use std::sync::Arc;

use systemprompt_device_members::routines::{ExecStart, RunPlace};

use super::brief::{REVISE, phase_brief, title};
use super::drive::{Drive, Work};
use super::effects::{exec_text, refusal};
use super::judge::ExecJudge;
use crate::files::{Kept, changed, counted, merge, numstat, repository, root, snapshot};
use crate::handle::PlansError;
use crate::machine::{DEFAULT_ROUNDS, Event, Milestone, State};
use crate::reason::{Reason, code};
use crate::store::{Plan, read_plan, update_phase};
use crate::verify::{self, CheckRun, load_approval};

impl Drive {
    pub(crate) fn check(&mut self, dir: &Path, phase: &str, attempt: u64, round: u32) {
        let Ok(plan) = read_plan(dir) else { return };
        let Some(own) = plan.phase(phase).cloned() else {
            return;
        };
        self.record_files(dir, &plan, phase);
        let approval = self
            .handle
            .state_dir()
            .and_then(|state| load_approval(&state, dir));
        let project = self.project(dir);
        let judge = ExecJudge {
            executor: self.handle.executor(),
            directory: project,
            title: title(&plan, phase),
        };
        let watch = Arc::clone(&self.runs);
        let (dir, plans) = (dir.to_path_buf(), self.plans.clone());
        let rounds = own.front.rounds.unwrap_or(DEFAULT_ROUNDS);
        let expect = own.front.verify.as_ref().and_then(|verify| verify.expect);
        self.work.spawn(async move {
            let outcome = verify::run(CheckRun {
                dir: &dir,
                plans: &plans,
                phase: &own,
                round,
                approval: approval.as_ref(),
                judge: &judge,
                watch: watch.as_ref(),
            })
            .await;
            Work::Checked {
                dir,
                attempt,
                rounds,
                outcome: outcome.for_machine(expect),
            }
        });
    }

    fn record_files(&mut self, dir: &Path, plan: &Plan, phase: &str) {
        let project = self.project(dir);
        let Some(live) = self.live.get_mut(dir) else {
            return;
        };
        let Some(before) = live.before.take() else {
            return;
        };
        let Some(session) = live.state.session().map(str::to_owned) else {
            return;
        };
        let top = root(&project);
        let mut read = changed(&before, &snapshot(&top));
        if repository(&top) {
            read = counted(read, &numstat(&top));
        }
        let Some(own) = plan.phase(phase) else { return };
        let kept = merge(&Kept::of(&own.front), &read, &session);
        if let Err(error) = update_phase(self.handle.locks(), dir, phase, |front| {
            kept.into_front(front);
        }) {
            tracing::warn!(%error, "a phase's files could not be written");
        }
    }

    pub(crate) fn here(&mut self, plan: &Plan, phase: &str) {
        let Some(here) = self.handle.here() else {
            if let Some(live) = self.live.get_mut(&plan.dir) {
                live.state = State::Blocked {
                    reason: Reason::code(code::WITHHELD),
                    round: 0,
                    session: None,
                };
            }
            self.persist(&plan.dir, phase);
            self.notify(&plan.dir, phase, Milestone::Blocked);
            return;
        };
        let Some(own) = plan.phase(phase) else { return };
        let project = self.project(&plan.dir);
        let text = phase_brief(plan, own, &project, None);
        let (conversation, dir, id) = (
            plan.front.conversation.clone(),
            plan.dir.clone(),
            own.id.clone(),
        );
        let attempt = self.next_attempt();
        self.dispatch(
            &plan.dir,
            Event::Start {
                attempt,
                person: true,
                held: None,
                pending: false,
            },
        );
        self.work.spawn(async move {
            let result = here
                .prompt(&conversation, &project, text)
                .await
                .map_err(|refused| {
                    let cause = Reason::plain(&refused.cause.to_string());
                    Reason::code(code::START_FAILED).caused(cause)
                });
            Work::Here {
                dir,
                phase: id,
                result,
            }
        });
    }

    pub(crate) fn revise(&mut self, dir: &Path, text: &str) {
        let Some(executor) = self.handle.executor() else {
            self.refuse(dir, None, Reason::code(code::NO_ENGINE));
            return;
        };
        let start = ExecStart {
            place: RunPlace::Local,
            directory: dir.to_path_buf(),
            text: format!("{REVISE}\n\n<request>\n{text}\n</request>"),
            agent: None,
            model: None,
            title: dir
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            origin: None,
            resume: None,
        };
        let dir = dir.to_path_buf();
        self.work.spawn(async move {
            let result = executor
                .start(start)
                .await
                .map_err(|error| refusal(&PlansError::of(error)));
            Work::Revising { dir, result }
        });
    }

    pub(crate) fn finished(&mut self, work: Work) {
        match work {
            Work::Opened {
                dir,
                attempt,
                result: Ok(exec),
            } => {
                let session = exec_text(&exec);
                let mut renamed = None;
                if let Some(live) = self.live.get_mut(&dir) {
                    live.exec = Some(exec);
                    // Why: a follow-up prompt is a new session that carries
                    // the phase on; the phase now names that session.
                    if let State::Running {
                        attempt: own_attempt,
                        session: Some(own),
                        ..
                    } = &mut live.state
                        && *own_attempt == attempt
                    {
                        own.clone_from(&session);
                        renamed = Some(live.phase.clone());
                    }
                }
                if let Some(phase) = renamed {
                    self.persist(&dir, &phase);
                }
                self.dispatch(&dir, Event::Opened { attempt, session });
            },
            Work::Opened {
                dir,
                attempt,
                result: Err(reason),
            } => self.dispatch(&dir, Event::Failed { attempt, reason }),
            Work::Checked {
                dir,
                attempt,
                rounds,
                outcome,
            } => self.dispatch(
                &dir,
                Event::Checked {
                    attempt,
                    rounds,
                    outcome,
                },
            ),
            Work::Revising {
                dir,
                result: Ok(exec),
            } => {
                self.revising.insert(exec, dir);
            },
            Work::Revising {
                dir,
                result: Err(reason),
            } => self.refuse(&dir, None, reason),
            Work::Here {
                dir,
                phase,
                result: Err(reason),
            } => self.refuse(&dir, Some(&phase), reason),
            Work::Here { .. } => {},
        }
    }
}
