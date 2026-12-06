//! Reading a conversation's plans and changing a plan's front.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::plans::{
    DecisionHow, DecisionStatus, PhaseStatus, PlanChangeError, PlanFront, split_front,
};
use systemprompt_device_members::routines::{
    DecisionAnswer, DecisionFile, PlanFileError, answer_decision, read_decisions, read_plan_front,
    set_phase_status, write_plan_front,
};

use systemprompt_plans_runner::PlansError;

use super::runner::PlanRunner;
use super::{PlanChange, PlansEffect, PlansEvent};

// Why: the person's own changes are recorded as theirs, as `DynWork` does.
const BY: &str = "user";

/// Why the plan files could not be read or changed.
#[derive(Debug, thiserror::Error)]
pub enum PlansFault {
    #[error(transparent)]
    File(#[from] PlanFileError),
    #[error(transparent)]
    Change(#[from] PlanChangeError),
    #[error("the plans folder could not be read")]
    Io(#[from] std::io::Error),
    #[error("the decision was already answered")]
    Stale,
    #[error("this app has no plan runner")]
    NoRunner,
    #[error("the plan runner refused the press")]
    Refused(#[from] PlansError),
}

impl PlansFault {
    pub fn shown(&self) -> String {
        match self {
            Self::Refused(error) => error.code().to_owned(),
            other => other.to_string(),
        }
    }
}

/// One plan as read from its folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRead {
    pub dir: PathBuf,
    pub front: PlanFront,
    pub goal: String,
    pub phases: Vec<PhaseRead>,
    pub decisions: Vec<DecisionFile>,
}

/// One phase as its front states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseRead {
    pub id: String,
    pub title: String,
    pub status: PhaseStatus,
    pub executor: Option<String>,
    pub round: Option<u32>,
    pub rounds: Option<u32>,
    pub minutes: Option<u64>,
    pub files: Vec<FileRead>,
    pub result: Option<String>,
}

// Why: one file a phase changed, as its front keeps it: the plans contract's
// own record.
pub(crate) use systemprompt_device_members::routines::plans::FileChange as FileRead;

// Why: a phase front's flat keys are all the panel draws; a phase written
// by hand that the plan cannot read still lists, as pending.
fn flat(front: &str, key: &str) -> Option<String> {
    front.lines().find_map(|line| {
        let rest = line.strip_prefix(key)?.strip_prefix(':')?;
        Some(rest.trim().trim_matches(['"', '\'']).to_owned())
    })
}

// Why: a file not written yet reads as empty, as the plan's own reader
// does; one that is there but cannot be read is named in the log.
fn text_of(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "a plan file could not be read");
            String::new()
        },
    }
}

fn phase_of(dir: &Path) -> Option<PhaseRead> {
    let id = dir.file_name()?.to_str()?.to_owned();
    let text = text_of(&dir.join("phase.md"));
    let front = split_front(&text).map_or("", |(front, _)| front);
    let status = flat(front, "status")
        .and_then(|s| serde_json::from_value(serde_json::Value::String(s)).ok())
        .unwrap_or_default();
    let result = text_of(&dir.join("result.md"));
    let number = |key: &str| flat(front, key).and_then(|n| n.parse().ok());
    Some(PhaseRead {
        title: flat(front, "title").unwrap_or_else(|| id.clone()),
        id,
        status,
        executor: flat(front, "executor"),
        round: number("round"),
        rounds: number("rounds"),
        minutes: minutes_of(flat(front, "started"), flat(front, "ended")),
        files: files_of(front),
        result: (!result.trim().is_empty()).then_some(result),
    })
}

fn minutes_of(started: Option<String>, ended: Option<String>) -> Option<u64> {
    let at = |text: Option<String>| DateTime::parse_from_rfc3339(&text?).ok();
    let seconds = (at(ended)? - at(started)?).num_seconds();
    u64::try_from(seconds).ok().map(|s| (s + 30) / 60)
}

// Why: the runner keeps a phase's changed files as a block list under
// `files:` (`- path:`, then `add:` and `del:`); the panel reads that
// shape line by line, as it reads the front's flat keys.
fn files_of(front: &str) -> Vec<FileRead> {
    let mut out: Vec<FileRead> = Vec::new();
    let mut inside = false;
    for line in front.lines() {
        if !line.starts_with([' ', '-']) {
            inside = line.trim_end() == "files:";
            continue;
        }
        if !inside {
            continue;
        }
        let item = line.trim_start();
        let (fresh, item) = item
            .strip_prefix("- ")
            .map_or((false, item), |rest| (true, rest.trim_start()));
        let Some((key, value)) = item.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        match (fresh, key.trim(), out.last_mut()) {
            (true, "path", _) => out.push(FileRead {
                path: value.to_owned(),
                add: None,
                del: None,
            }),
            (false, "add", Some(file)) => file.add = value.parse().ok(),
            (false, "del", Some(file)) => file.del = value.parse().ok(),
            _ => {},
        }
    }
    out
}

fn folders(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

pub fn read_plan(dir: &Path) -> Result<PlanRead, PlansFault> {
    let (front, _) = read_plan_front(dir)?;
    let goal = text_of(&dir.join("goal.md"));
    let phases = folders(&dir.join("phases"))
        .iter()
        .filter_map(|phase| phase_of(phase))
        .collect();
    Ok(PlanRead {
        dir: dir.to_path_buf(),
        front,
        goal: goal.trim().to_owned(),
        phases,
        decisions: read_decisions(dir),
    })
}

// Why: a folder that holds no readable plan is skipped, not a failure of
// the list.
pub fn list_plans(work: &Path) -> Vec<PlanRead> {
    folders(&work.join(RoutinesConfig::dynwork().plans_dir))
        .iter()
        .filter_map(|dir| read_plan(dir).ok())
        .collect()
}

fn change_front(dir: &Path, change: &PlanChange) -> Result<(), PlansFault> {
    let (mut front, body) = read_plan_front(dir)?;
    match change {
        PlanChange::Activate => front.activate(BY, &Utc::now().to_rfc3339())?,
        PlanChange::Pause => front.pause()?,
        PlanChange::Resume => front.resume()?,
        PlanChange::Cancel => front.cancel()?,
        PlanChange::Answer { .. } | PlanChange::Phase { .. } => return Ok(()),
    }
    write_plan_front(dir, &front, &body)?;
    Ok(())
}

fn change(dir: &Path, change: &PlanChange) -> Result<PlanRead, PlansFault> {
    match change {
        PlanChange::Answer {
            file,
            answer,
            picked,
        } => {
            let pending = read_decisions(dir)
                .iter()
                .any(|d| &d.file == file && d.front.status == DecisionStatus::Pending);
            if !pending {
                return Err(PlansFault::Stale);
            }
            let at = Utc::now().to_rfc3339();
            let how = if *picked {
                DecisionHow::Option
            } else {
                DecisionHow::Text
            };
            let answer = DecisionAnswer {
                answer,
                by: BY,
                at: &at,
                how,
            };
            answer_decision(dir, file, answer)?;
        },
        PlanChange::Phase { id, status } => set_phase_status(dir, id, *status)?,
        front => change_front(dir, front)?,
    }
    read_plan(dir)
}

// Why: a file of the plan folder by its relative path; a path that
// climbs out of the folder is not read.
fn read_file(dir: &Path, name: &str) -> Option<String> {
    let inside = Path::new(name)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    inside
        .then(|| fs::read_to_string(dir.join(name)).ok())
        .flatten()
}

fn ran(
    runner: Option<&dyn PlanRunner>,
    work: impl FnOnce(&dyn PlanRunner) -> Result<(), PlansError>,
) -> PlansEvent {
    let taken = runner.map_or(Err(PlansFault::NoRunner), |runner| {
        work(runner).map_err(PlansFault::Refused)
    });
    PlansEvent::Ran(taken.map_err(Arc::new))
}

pub fn carry_with(effect: PlansEffect, runner: Option<&dyn PlanRunner>) -> PlansEvent {
    match effect {
        PlansEffect::List(work) => PlansEvent::Listed(Ok(list_plans(&work))),
        PlansEffect::Change { dir, change: what } => {
            PlansEvent::Changed(change(&dir, &what).map(Box::new).map_err(Arc::new))
        },
        PlansEffect::Run { dir, mode } => ran(runner, |r| r.run(&dir, &mode)),
        PlansEffect::Retry { dir, phase, model } => {
            ran(runner, |r| r.retry(&dir, &phase, model.as_deref()))
        },
        PlansEffect::Revise { dir, text } => ran(runner, |r| r.revise(&dir, &text)),
        PlansEffect::Approve { dir, by } => ran(runner, |r| r.approve(&dir, &by)),
        PlansEffect::Read { dir, name } => PlansEvent::Read {
            text: read_file(&dir, &name),
            name,
        },
    }
}
