//! Writes to a plan folder: each file whole through a temporary, each plan's
//! writes one at a time.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;
use systemprompt_device_members::routines::plans::{PhaseFront, PlanFront, PlanLevel};

use super::{
    GOAL_FILE, PHASE_FILE, PHASES, PLAN_FILE, PlanError, PlanErrorKind, RESULT_FILE, read_front,
};

pub const BLOCKED_MARK: &str = "<!-- plans:blocked -->";

/// One lock per plan folder, so this process writes a plan's files one at a
/// time; the plans handle owns the one registry its runner and tools share.
#[derive(Debug, Default)]
pub struct PlanLocks {
    held: Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>,
}

impl PlanLocks {
    pub fn locked<A>(&self, dir: &Path, work: impl FnOnce() -> A) -> A {
        let lock = {
            let mut all = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(all.entry(dir.to_path_buf()).or_default())
        };
        let _held = lock.lock().unwrap_or_else(PoisonError::into_inner);
        work()
    }
}

pub fn write_atomic(file: &Path, text: &str) -> Result<(), PlanError> {
    let io = |error: std::io::Error| PlanError::new(file, PlanErrorKind::Io, &error);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    let staged = file.with_extension("next");
    let mut written = fs::File::create(&staged).map_err(io)?;
    written.write_all(text.as_bytes()).map_err(io)?;
    written.sync_all().map_err(io)?;
    drop(written);
    fs::rename(&staged, file).map_err(io)?;
    sync_parent(file).map_err(io)
}

// Why: a rename is durable only once its directory is; Windows cannot open a
// directory as a file, and there NTFS journals the rename itself.
#[cfg(unix)]
fn sync_parent(file: &Path) -> std::io::Result<()> {
    match file.parent() {
        Some(parent) => fs::File::open(parent)?.sync_all(),
        None => Ok(()),
    }
}

#[cfg(not(unix))]
const fn sync_parent(_file: &Path) -> std::io::Result<()> {
    Ok(())
}

fn render<T: Serialize>(file: &Path, front: &T, body: &str) -> Result<String, PlanError> {
    let yaml = serde_yaml::to_string(front)
        .map_err(|error| PlanError::new(file, PlanErrorKind::Yaml, &error))?;
    Ok(format!("---\n{yaml}---\n\n{body}"))
}

fn rewrite<T: Serialize + DeserializeOwned>(
    locks: &PlanLocks,
    dir: &Path,
    file: &Path,
    change: impl FnOnce(&mut T),
) -> Result<T, PlanError> {
    locks.locked(dir, || {
        let (mut front, body): (T, String) = read_front(file)?;
        change(&mut front);
        write_atomic(file, &render(file, &front, &body)?)?;
        Ok(front)
    })
}

// Why: a caller's name must stay one path segment inside its folder.
fn segment(dir: &Path, name: &str) -> Result<PathBuf, PlanError> {
    let plain = Path::new(name).file_name().is_some_and(|own| own == name);
    if plain {
        Ok(dir.join(name))
    } else {
        Err(PlanError::new(dir, PlanErrorKind::Unknown, &name))
    }
}

pub fn update_plan(
    locks: &PlanLocks,
    dir: &Path,
    change: impl FnOnce(&mut PlanFront),
) -> Result<PlanFront, PlanError> {
    rewrite(locks, dir, &dir.join(PLAN_FILE), change)
}

pub fn write_body(locks: &PlanLocks, dir: &Path, body: &str) -> Result<(), PlanError> {
    let file = dir.join(PLAN_FILE);
    locks.locked(dir, || {
        let (front, _old): (PlanFront, String) = read_front(&file)?;
        write_atomic(&file, &render(&file, &front, body)?)
    })
}

pub fn update_phase(
    locks: &PlanLocks,
    dir: &Path,
    phase: &str,
    change: impl FnOnce(&mut PhaseFront),
) -> Result<PhaseFront, PlanError> {
    let file = segment(&dir.join(PHASES), phase)?.join(PHASE_FILE);
    rewrite(locks, dir, &file, change)
}

pub fn write_phase(
    locks: &PlanLocks,
    dir: &Path,
    phase: &str,
    front: &PhaseFront,
    body: &str,
) -> Result<(), PlanError> {
    let file = segment(&dir.join(PHASES), phase)?.join(PHASE_FILE);
    let text = render(&file, front, body)?;
    locks.locked(dir, || write_atomic(&file, &text))
}

pub fn remove_phase(locks: &PlanLocks, dir: &Path, phase: &str) -> Result<(), PlanError> {
    let folder = segment(&dir.join(PHASES), phase)?;
    locks.locked(dir, || {
        fs::remove_dir_all(&folder)
            .map_err(|error| PlanError::new(&folder, PlanErrorKind::Io, &error))
    })
}

pub fn write_result(
    locks: &PlanLocks,
    dir: &Path,
    phase: &str,
    text: &str,
) -> Result<(), PlanError> {
    let file = segment(&dir.join(PHASES), phase)?.join(RESULT_FILE);
    locks.locked(dir, || write_atomic(&file, text))
}

// Why: what an earlier call wrote after the same mark is replaced, so a
// phase blocked again keeps one reason of the runner, and the agent's text
// before the mark stays.
pub fn append_result(
    locks: &PlanLocks,
    dir: &Path,
    phase: &str,
    text: &str,
    mark: &str,
) -> Result<(), PlanError> {
    let file = segment(&dir.join(PHASES), phase)?.join(RESULT_FILE);
    locks.locked(dir, || {
        let old = match fs::read_to_string(&file) {
            Ok(old) => old,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(PlanError::new(&file, PlanErrorKind::Io, &error)),
        };
        let kept = old
            .find(mark)
            .map_or(old.as_str(), |at| &old[..at])
            .trim_end();
        let lead = if kept.is_empty() {
            String::new()
        } else {
            format!("{kept}\n\n")
        };
        write_atomic(&file, &format!("{lead}{mark}\n{text}\n"))
    })
}

#[derive(Debug, Clone)]
pub struct NewPlan<'a> {
    pub title: &'a str,
    pub level: PlanLevel,
    pub conversation: &'a str,
    pub by: &'a str,
    pub now: chrono::DateTime<chrono::Utc>,
    pub goal: &'a str,
    pub body: &'a str,
}

pub fn create_plan(plans: &Path, plan: &NewPlan<'_>) -> Result<PathBuf, PlanError> {
    let stem = format!(
        "{}-{}",
        plan.now.format("%Y-%m"),
        crate::decisions::slug(plan.title)
    );
    let mut dir = plans.join(&stem);
    let mut n = 2;
    while dir.exists() {
        dir = plans.join(format!("{stem}-{n}"));
        n += 1;
    }
    let front = PlanFront {
        id: dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&stem)
            .to_owned(),
        title: plan.title.to_owned(),
        conversation: plan.conversation.to_owned(),
        level: plan.level,
        created: plan.now.to_rfc3339(),
        created_by: plan.by.to_owned(),
        activated: None,
        activated_by: None,
        paused: None,
        cancelled: None,
    };
    let file = dir.join(PLAN_FILE);
    write_atomic(&file, &render(&file, &front, plan.body)?)?;
    write_atomic(&dir.join(GOAL_FILE), plan.goal)?;
    Ok(dir)
}
