//! What an install leaves for the next launch, read and removed once. The
//! Windows installer writes `update-result.json` (`{"version", "ok",
//! "code"}`) into the app's data root; before any install the window writes
//! `update-pending.json` (`{"version", "notes"}`) beside it, so a launch on
//! the new version, on any platform, finds the notes kept at install time.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::strings;

pub const RESULT_FILE: &str = "update-result.json";
pub const PENDING_FILE: &str = "update-pending.json";
// Why: the installer's codes (packaging/harness/windows/harness.nsi): 0
// installed, 1 the install failed, 2 the app was still running.
const CODE_RUNNING: i64 = 2;

#[derive(Debug, Deserialize)]
struct InstallerResult {
    version: String,
    ok: bool,
    #[serde(default)]
    code: Option<i64>,
}

/// The release an install is about to put in place, kept for its notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub version: String,
    #[serde(default)]
    pub notes: Option<String>,
}

/// What the last install left: the version it installed, whether it took,
/// why not, and the notes kept for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub version: String,
    pub ok: bool,
    pub cause: Option<String>,
    pub notes: Option<String>,
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    let bytes = std::fs::read(path).ok()?;
    match serde_json::from_slice(&bytes) {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "an update marker could not be read");
            None
        },
    }
}

fn remove(path: &Path) {
    if let Err(error) = std::fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(%error, path = %path.display(), "an update marker could not be removed");
    }
}

// Why: written through a temporary file, as the installer writes its result.
pub fn keep_pending(root: &Path, pending: &Pending) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(pending).map_err(std::io::Error::other)?;
    let path = root.join(PENDING_FILE);
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, path)
}

/// Reads and removes the markers under `root` for the build `running`:
/// the installer's result where there is one, else a pending release that is
/// the one now running (an install that relaunched it).
#[must_use]
pub fn take(root: &Path, running: &str) -> Option<Marker> {
    let result_path = root.join(RESULT_FILE);
    let pending_path = root.join(PENDING_FILE);
    let result: Option<InstallerResult> = read(&result_path);
    let pending: Option<Pending> = read(&pending_path);
    remove(&result_path);
    remove(&pending_path);
    let notes_for = |version: &str| {
        pending
            .as_ref()
            .filter(|p| p.version == version)
            .and_then(|p| p.notes.clone())
    };
    if let Some(result) = result {
        let cause = (!result.ok).then(|| {
            if result.code == Some(CODE_RUNNING) {
                strings::RESULT_RUNNING.to_owned()
            } else {
                strings::RESULT_FAILED.to_owned()
            }
        });
        return Some(Marker {
            notes: notes_for(&result.version),
            version: result.version,
            ok: result.ok,
            cause,
        });
    }
    let pending = pending.filter(|p| p.version == running)?;
    Some(Marker {
        version: pending.version,
        ok: true,
        cause: None,
        notes: pending.notes,
    })
}
