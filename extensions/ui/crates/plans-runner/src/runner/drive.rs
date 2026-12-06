//! The runner's state: the plans it drives, one phase at a time each, and
//! how a command, an executor update or finished work moves them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use systemprompt_device_members::routines::plans::{Executor, PhaseStatus, PlanState};
use systemprompt_device_members::routines::{ExecRef, ExecUpdate};
use systemprompt_routines::model::RoutineRunState;
use tokio::task::JoinSet;

use super::runs::RunsStore;
use crate::decisions::held_question;
use crate::files::Snapshot;
use crate::handle::{ChangeKind, PlanChange, PlanRunMode, PlansHandle};
use crate::machine::{COMPLETE, Ending, Event, State, from_disk};
use crate::reason::{Reason, code};
use crate::store::{Plan, read_plan};

#[derive(Debug)]
pub(crate) struct Live {
    pub(crate) mode: PlanRunMode,
    pub(crate) model: Option<String>,
    pub(crate) phase: String,
    pub(crate) state: State,
    pub(crate) exec: Option<ExecRef>,
    pub(crate) before: Option<Snapshot>,
}

#[derive(Debug)]
pub(crate) enum Work {
    Opened {
        dir: PathBuf,
        attempt: u64,
        result: Result<ExecRef, Reason>,
    },
    Checked {
        dir: PathBuf,
        attempt: u64,
        rounds: u32,
        outcome: crate::machine::Outcome,
    },
    Revising {
        dir: PathBuf,
        result: Result<ExecRef, Reason>,
    },
    Here {
        dir: PathBuf,
        phase: String,
        result: Result<(), Reason>,
    },
}

pub(crate) struct Drive {
    pub(crate) handle: PlansHandle,
    pub(crate) plans: PathBuf,
    pub(crate) runs: Arc<RunsStore>,
    pub(crate) live: HashMap<PathBuf, Live>,
    pub(crate) revising: HashMap<ExecRef, PathBuf>,
    pub(crate) attempt: u64,
    pub(crate) work: JoinSet<Work>,
}

// Why: the next phase in order that has not ended and whose phases it
// depends on have all ended.
pub fn next_phase(plan: &Plan) -> Option<String> {
    plan.phases
        .iter()
        .find(|phase| {
            !phase.status().ended()
                && phase
                    .front
                    .depends
                    .iter()
                    .all(|key| plan.phase(key).is_none_or(|other| other.status().ended()))
        })
        .map(|phase| phase.id.clone())
}

impl Drive {
    pub(crate) fn new(handle: PlansHandle, plans: PathBuf, runs: Arc<RunsStore>) -> Self {
        Self {
            handle,
            plans,
            runs,
            live: HashMap::new(),
            revising: HashMap::new(),
            attempt: 0,
            work: JoinSet::new(),
        }
    }

    pub(crate) const fn next_attempt(&mut self) -> u64 {
        self.attempt += 1;
        self.attempt
    }

    pub(crate) fn refuse(&self, dir: &Path, phase: Option<&str>, reason: Reason) {
        self.handle.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: phase.map(str::to_owned),
            kind: ChangeKind::Refused(reason),
        });
    }

    pub(crate) fn stop_checks(&self) {
        let mut left = 0_usize;
        for recorded in self.runs.snapshot().groups {
            if let Err(fault) = crate::verify::stop_recorded(&recorded) {
                tracing::warn!(%fault, "a recorded check group was not signalled");
                left += usize::from(fault.may_be_left_running());
            }
        }
        if left > 0 {
            let reason = Reason::code(code::LEFT_RUNNING).with("count", &left);
            self.handle.report_fault(self.runs.state(), reason);
        }
        if let Err(error) = self.runs.clear_checks() {
            let reason = Reason::code(code::STORE).with("kind", error.kind());
            self.handle.report_fault(self.runs.state(), reason);
        }
    }

    pub(crate) fn forget(&self, dir: &Path) {
        if let Err(error) = self.runs.remove_plan(dir) {
            self.refuse(
                dir,
                None,
                Reason::code(code::STORE).with("kind", error.kind()),
            );
        }
    }

    pub(crate) fn resume(&mut self) {
        self.stop_checks();
        for entry in self.runs.snapshot().plans {
            self.begin(&entry.dir, entry.mode, entry.model, true);
        }
    }

    pub(crate) fn begin(
        &mut self,
        dir: &Path,
        mode: PlanRunMode,
        model: Option<String>,
        recover: bool,
    ) {
        let plan = match read_plan(dir) {
            Ok(plan) => plan,
            Err(error) => {
                self.refuse(
                    dir,
                    None,
                    Reason::code(code::STORE).with("kind", &error.kind.code()),
                );
                self.forget(dir);
                return;
            },
        };
        match plan.state() {
            PlanState::Finished | PlanState::Cancelled => {
                self.end(dir);
                return;
            },
            PlanState::Draft | PlanState::Paused => return,
            _ => {},
        }
        let Some(id) = next_phase(&plan) else {
            return;
        };
        let Some(phase) = plan.phase(&id) else { return };
        let front = &phase.front;
        let state = from_disk(front.status, front.round, front.session.clone(), None);
        let attempt = self.next_attempt();
        let held = held_question(&plan, &id);
        self.live.insert(
            dir.to_path_buf(),
            Live {
                mode,
                model,
                phase: id.clone(),
                state,
                exec: None,
                before: None,
            },
        );
        let midway = matches!(
            front.status,
            Some(PhaseStatus::Running | PhaseStatus::Verifying | PhaseStatus::Waiting)
        );
        if recover && midway {
            self.dispatch(
                dir,
                Event::Recover {
                    attempt,
                    pending: false,
                    held,
                },
            );
            return;
        }
        if front.executor == Executor::Here
            && front.status.unwrap_or_default() == PhaseStatus::Pending
            && held.is_none()
        {
            self.here(&plan, &id);
            return;
        }
        let person = front.executor == Executor::Person;
        self.dispatch(
            dir,
            Event::Start {
                attempt,
                person,
                held,
                pending: false,
            },
        );
    }

    pub(crate) fn end(&mut self, dir: &Path) {
        self.live.remove(dir);
        self.forget(dir);
        self.handle.publish(PlanChange {
            dir: dir.to_path_buf(),
            phase: None,
            kind: ChangeKind::Ended,
        });
    }

    pub(crate) fn update(&mut self, update: ExecUpdate) {
        match update {
            ExecUpdate::Asked { run, .. } => {
                let Some((dir, attempt)) = self.owner(&run) else {
                    return;
                };
                self.dispatch(&dir, Event::PermissionAsked { attempt });
            },
            ExecUpdate::Ended {
                run,
                state,
                text,
                failure,
            } => {
                if let Some(dir) = self.revising.remove(&run) {
                    self.handle.publish(PlanChange {
                        dir,
                        phase: None,
                        kind: ChangeKind::Revised,
                    });
                    return;
                }
                let Some((dir, attempt)) = self.owner(&run) else {
                    return;
                };
                let outcome = match state {
                    RoutineRunState::Ok
                        if text.as_deref().is_some_and(|text| text.contains(COMPLETE)) =>
                    {
                        Ending::Finished
                    },
                    RoutineRunState::Ok | RoutineRunState::Cancelled => Ending::Cut,
                    _ => Ending::Failed,
                };
                let phase = self
                    .live
                    .get(&dir)
                    .map(|live| live.phase.clone())
                    .unwrap_or_default();
                let held = read_plan(&dir)
                    .ok()
                    .and_then(|plan| held_question(&plan, &phase));
                let detail = failure.map(|failure| failure.message);
                self.dispatch(
                    &dir,
                    Event::Idle {
                        attempt,
                        outcome,
                        detail,
                        held,
                        answered: false,
                    },
                );
            },
        }
    }

    fn owner(&self, run: &ExecRef) -> Option<(PathBuf, u64)> {
        self.live.iter().find_map(|(dir, live)| {
            (live.exec.as_ref() == Some(run))
                .then(|| live.state.attempt().map(|attempt| (dir.clone(), attempt)))?
        })
    }
}
