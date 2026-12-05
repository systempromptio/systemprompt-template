//! Reading a conversation's plans and changing a plan's front.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use systemprompt_device_members::routines::config::RoutinesConfig;
use systemprompt_device_members::routines::plans::{
    DecisionHow, PhaseStatus, PlanChangeError, PlanFront, split_front,
};
use systemprompt_device_members::routines::{
    DecisionAnswer, DecisionFile, PlanFileError, answer_decision, read_decisions, read_plan_front,
    set_phase_status, write_plan_front,
};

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
}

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
    Some(PhaseRead {
        title: flat(front, "title").unwrap_or_else(|| id.clone()),
        id,
        status,
    })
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

pub(super) fn read_plan(dir: &Path) -> Result<PlanRead, PlansFault> {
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

pub fn carry(effect: PlansEffect) -> PlansEvent {
    match effect {
        PlansEffect::List(work) => PlansEvent::Listed(Ok(list_plans(&work))),
        PlansEffect::Change { dir, change: what } => {
            PlansEvent::Changed(change(&dir, &what).map(Box::new).map_err(Arc::new))
        },
    }
}
