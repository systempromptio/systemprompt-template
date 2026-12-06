//! The files a phase changed, for `files` in its `phase.md` (a port of
//! `DynWork`'s files.ts).
//!
//! The engine's session diff is not reachable from a member, so the runner
//! snapshots the project before a phase session and compares after it; in a git
//! repository the line counts come from `git diff --numstat`. Paths are
//! relative to the root, with `/`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use systemprompt_device_members::routines::plans::{FileChange, PhaseFront};

const SKIPPED: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    ".dynwork",
];
const MAX_ENTRIES: usize = 50_000;
const MAX_DEPTH: usize = 24;

pub fn root(directory: &Path) -> PathBuf {
    let real = fs::canonicalize(directory).unwrap_or_else(|_missing| directory.to_path_buf());
    real.ancestors()
        .find(|folder| folder.join(".git").exists())
        .map_or_else(|| real.clone(), Path::to_path_buf)
}

pub fn repository(directory: &Path) -> bool {
    root(directory).join(".git").exists()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot(BTreeMap<String, (u64, Option<SystemTime>)>);

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn snapshot(root: &Path) -> Snapshot {
    let mut seen = BTreeMap::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((folder, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            if seen.len() >= MAX_ENTRIES {
                return Snapshot(seen);
            }
            let path = entry.path();
            let name = entry.file_name();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if depth < MAX_DEPTH && !SKIPPED.iter().any(|skip| name == *skip) {
                    stack.push((path, depth + 1));
                }
            } else if let (Ok(meta), Ok(relative)) = (entry.metadata(), path.strip_prefix(root)) {
                seen.insert(slashed(relative), (meta.len(), meta.modified().ok()));
            }
        }
    }
    Snapshot(seen)
}

pub fn changed(before: &Snapshot, after: &Snapshot) -> Vec<FileChange> {
    let paths: BTreeSet<&String> = before.0.keys().chain(after.0.keys()).collect();
    paths
        .into_iter()
        .filter(|path| before.0.get(*path) != after.0.get(*path))
        .map(|path| FileChange {
            path: path.clone(),
            add: None,
            del: None,
        })
        .collect()
}

pub fn numstat(root: &Path) -> BTreeMap<String, (u64, u64)> {
    let Ok(out) = std::process::Command::new("git")
        .args(["diff", "--numstat", "HEAD"])
        .current_dir(root)
        .output()
    else {
        return BTreeMap::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let add = parts.next()?.parse().ok()?;
            let del = parts.next()?.parse().ok()?;
            Some((parts.next()?.replace('\\', "/"), (add, del)))
        })
        .collect()
}

pub fn counted(files: Vec<FileChange>, counts: &BTreeMap<String, (u64, u64)>) -> Vec<FileChange> {
    files
        .into_iter()
        .map(|file| match counts.get(&file.path) {
            Some((add, del)) => FileChange {
                add: Some(*add),
                del: Some(*del),
                ..file
            },
            None => file,
        })
        .collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    pub files: Vec<FileChange>,
    pub files_before: Vec<FileChange>,
    pub files_session: Option<String>,
}

impl Kept {
    pub fn of(front: &PhaseFront) -> Self {
        Self {
            files: front.files.clone(),
            files_before: front.files_before.clone(),
            files_session: front.files_session.clone(),
        }
    }

    pub fn into_front(self, front: &mut PhaseFront) {
        front.files = self.files;
        front.files_before = self.files_before;
        front.files_session = self.files_session;
    }
}

fn add(path: &str, a: Option<&FileChange>, b: &FileChange) -> FileChange {
    if a.and_then(|a| a.add).is_none() && b.add.is_none() {
        return FileChange {
            path: path.to_owned(),
            add: None,
            del: None,
        };
    }
    let sum =
        |pick: fn(&FileChange) -> Option<u64>| a.and_then(pick).unwrap_or(0) + pick(b).unwrap_or(0);
    FileChange {
        path: path.to_owned(),
        add: Some(sum(|f| f.add)),
        del: Some(sum(|f| f.del)),
    }
}

// Why: a read of the same session replaces that session's part but never
// shrinks it; a read of a new session adds to everything kept.
pub fn merge(kept: &Kept, read: &[FileChange], session: &str) -> Kept {
    let same = kept
        .files_session
        .as_deref()
        .is_none_or(|own| own == session);
    let before = if same {
        kept.files_before.clone()
    } else {
        kept.files.clone()
    };
    let earlier: BTreeMap<String, &FileChange> = before
        .iter()
        .map(|file| (file.path.replace('\\', "/"), file))
        .collect();
    let mut order: Vec<String> = Vec::new();
    let mut all: BTreeMap<String, FileChange> = BTreeMap::new();
    for file in &kept.files {
        let key = file.path.replace('\\', "/");
        order.push(key.clone());
        all.insert(
            key.clone(),
            FileChange {
                path: key,
                ..file.clone()
            },
        );
    }
    for file in read {
        let key = file.path.replace('\\', "/");
        let sum = add(&key, earlier.get(&key).copied(), file);
        let past = all.get(&key).cloned();
        let next = match past {
            Some(past) if same => match (sum.add, past.add) {
                (Some(a), Some(b)) => FileChange {
                    path: key.clone(),
                    add: Some(a.max(b)),
                    del: Some(sum.del.unwrap_or(0).max(past.del.unwrap_or(0))),
                },
                (None, _) => past,
                (Some(_), None) => sum,
            },
            _ => sum,
        };
        if !all.contains_key(&key) {
            order.push(key.clone());
        }
        all.insert(key, next);
    }
    Kept {
        files: order.iter().filter_map(|key| all.remove(key)).collect(),
        files_before: before,
        files_session: Some(session.to_owned()),
    }
}
