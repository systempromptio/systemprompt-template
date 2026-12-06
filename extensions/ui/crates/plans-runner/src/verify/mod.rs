//! The check that closes a phase (a port of `DynWork`'s verify.ts).
//!
//! A `command` runs in the project folder with a time limit and one log per
//! round, in its own process group; an `ai` check asks a judge model whether
//! `result.md` meets the criterion; a `person` check waits for someone's OK.
//! Nothing a model wrote runs unless a person approved that exact text (and
//! time limit): a changed command needs approval again.

mod approvals;
mod group;
mod judge;
mod shell;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use systemprompt_device_members::routines::plans::VerifyKind;

pub use approvals::{load_approval, save_approval};
pub use group::{GroupMark, MarkError, SpawnMark, StaleGroup, spawn_mark, stop_recorded};
pub use judge::{JUDGE, Judge, JudgeError, Judged, Verdict, judge, verdict_of};
pub use shell::{CheckWatch, kill_group, kills, shell};

use crate::machine;
use crate::reason::{Reason, code};
use crate::store::{Phase, Plan};

pub const TIMEOUT: u64 = 600;
pub const MAX_TIMEOUT: u64 = 24 * 60 * 60;
pub const TAIL_LINES: usize = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckKind {
    Command,
    Ai,
    Person,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub phase: String,
    pub kind: CheckKind,
    pub run: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub at: String,
    pub by: String,
    pub checks: Vec<Check>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    Ran {
        pass: bool,
        exit: Option<i32>,
        log: PathBuf,
        tail: String,
    },
    Judged {
        pass: bool,
        reason: Reason,
    },
    Unrunnable {
        reason: Reason,
        tail: Option<String>,
    },
    Unapproved {
        check: Check,
        approved: Option<Check>,
    },
    Person,
}

impl CheckOutcome {
    // Why: a passing command that ran too few tests fails its round.
    pub fn for_machine(&self, expect: Option<u64>) -> machine::Outcome {
        match self {
            Self::Ran {
                pass: true, tail, ..
            } => machine::short(tail, expect).map_or(machine::Outcome::Pass, |reason| {
                machine::Outcome::Fail {
                    reason,
                    tail: tail.clone(),
                }
            }),
            Self::Ran {
                pass: false,
                exit,
                tail,
                ..
            } => machine::Outcome::Fail {
                reason: Reason::code(code::CHECK_FAILED).with(
                    "exit",
                    &exit.map_or_else(String::new, |exit| exit.to_string()),
                ),
                tail: tail.clone(),
            },
            Self::Judged { pass: true, .. } => machine::Outcome::Pass,
            Self::Judged {
                pass: false,
                reason,
            } => machine::Outcome::Fail {
                reason: reason.clone(),
                tail: String::new(),
            },
            Self::Unrunnable { reason, .. } => machine::Outcome::Unrunnable {
                reason: reason.clone(),
            },
            Self::Unapproved { check, .. } => machine::Outcome::Unapproved {
                reason: Reason::code(code::UNAPPROVED).with("phase", &check.phase),
            },
            Self::Person => machine::Outcome::Person,
        }
    }
}

pub fn check_of(phase: &Phase) -> Check {
    let verify = phase.front.verify.as_ref();
    Check {
        phase: phase.id.clone(),
        kind: match verify.map(|verify| verify.kind) {
            Some(VerifyKind::Command) => CheckKind::Command,
            Some(VerifyKind::Ai) => CheckKind::Ai,
            Some(VerifyKind::Person) => CheckKind::Person,
            None => CheckKind::None,
        },
        run: verify.and_then(|verify| verify.run.clone()),
        timeout: verify.and_then(|verify| verify.timeout),
    }
}

pub fn checks_of(plan: &Plan) -> Vec<Check> {
    plan.phases.iter().map(check_of).collect()
}

// Why: the limit compared is the one that would apply, so no limit and the
// default limit are the same check.
pub fn same(a: &Check, b: &Check) -> bool {
    a.phase == b.phase
        && a.kind == b.kind
        && a.run == b.run
        && a.timeout.unwrap_or(TIMEOUT) == b.timeout.unwrap_or(TIMEOUT)
}

pub fn problem(check: &Check) -> Option<Reason> {
    if check.kind == CheckKind::Command
        && check.run.as_deref().is_none_or(|run| run.trim().is_empty())
    {
        return Some(Reason::code(code::NO_COMMAND).with("phase", &check.phase));
    }
    match check.timeout {
        Some(limit) if limit == 0 || limit > MAX_TIMEOUT => Some(
            Reason::code(code::TIMEOUT)
                .with("phase", &check.phase)
                .with("timeout", &limit)
                .with("max", &MAX_TIMEOUT),
        ),
        _ => None,
    }
}

pub fn project_of(dir: &Path, plans: &Path) -> Option<PathBuf> {
    let parent = dir.parent()?;
    let mut project = parent.to_path_buf();
    for _ in plans.components() {
        project = project.parent()?.to_path_buf();
    }
    (project.join(plans) == parent).then_some(project)
}

#[derive(Clone, Copy)]
pub struct CheckRun<'a> {
    pub dir: &'a Path,
    pub plans: &'a Path,
    pub phase: &'a Phase,
    pub round: u32,
    pub approval: Option<&'a Approval>,
    pub judge: &'a dyn Judge,
    pub watch: &'a dyn CheckWatch,
}

impl std::fmt::Debug for CheckRun<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckRun")
            .field("dir", &self.dir)
            .field("round", &self.round)
            .finish_non_exhaustive()
    }
}

pub async fn run(input: CheckRun<'_>) -> CheckOutcome {
    let check = check_of(input.phase);
    let approved = input
        .approval
        .and_then(|approval| {
            approval
                .checks
                .iter()
                .find(|item| item.phase == check.phase)
        })
        .cloned();
    let Some(approved) = approved.filter(|approved| same(approved, &check)) else {
        let approved = input
            .approval
            .and_then(|approval| {
                approval
                    .checks
                    .iter()
                    .find(|item| item.phase == check.phase)
            })
            .cloned();
        return CheckOutcome::Unapproved { check, approved };
    };
    match approved.kind {
        CheckKind::Person => return CheckOutcome::Person,
        CheckKind::None => {
            return CheckOutcome::Unrunnable {
                reason: Reason::code(code::NO_CHECK),
                tail: None,
            };
        },
        _ => {},
    }
    let Some(command) = approved.run.clone() else {
        return CheckOutcome::Unrunnable {
            reason: Reason::code(code::NOTHING_TO_RUN),
            tail: None,
        };
    };
    if approved.kind == CheckKind::Ai {
        return judge(&command, input.phase.result.as_deref(), input.judge).await;
    }
    if let Some(reason) = problem(&approved) {
        return CheckOutcome::Unrunnable { reason, tail: None };
    }
    let Some(folder) = project_of(input.dir, input.plans) else {
        let reason = Reason::code(code::NOT_PLAN_FOLDER).with("dir", &input.dir.display());
        return CheckOutcome::Unrunnable { reason, tail: None };
    };
    let log =
        input
            .dir
            .join("logs")
            .join(format!("phase-{}-{}.log", check.phase, input.round.max(1)));
    shell(
        &command,
        &folder,
        &log,
        approved.timeout.unwrap_or(TIMEOUT),
        input.watch,
    )
    .await
}
