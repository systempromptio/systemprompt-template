//! The file the window's frames are kept in: every arrangement's window,
//! read whole at launch and written whole, never half-written.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Saved;

const FILE: &str = "desktop-window-frames.json";

/// Every arrangement's window, and the arrangement seen last (the one a
/// launch opens on before it can read the displays).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Frames {
    #[serde(default)]
    pub last: Option<String>,
    #[serde(default)]
    pub by_arrangement: BTreeMap<String, Saved>,
}

impl Frames {
    #[must_use]
    pub fn file(root: &Path) -> PathBuf {
        crate::live::paths::LivePaths::under(root.to_path_buf(), PathBuf::new())
            .state
            .join(FILE)
    }

    #[must_use]
    pub fn load(file: &Path) -> Self {
        std::fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn last_saved(&self) -> Option<Saved> {
        self.last
            .as_ref()
            .and_then(|key| self.by_arrangement.get(key))
            .copied()
    }

    // Why: a maximised or full-screen window keeps the plain frame it
    // returns to, unless the system reported that frame itself (Windows'
    // restore rect). Returns whether anything changed.
    pub fn record(&mut self, arrangement: &str, seen: Saved, plain_frame: bool) -> bool {
        let before = self.clone();
        let kept = self.by_arrangement.get(arrangement).map(|s| s.frame);
        let frame = match (plain_frame || !(seen.maximised || seen.full_screen), kept) {
            (false, Some(kept)) => kept,
            _ => seen.frame,
        };
        if frame.sane() {
            self.by_arrangement
                .insert(arrangement.to_owned(), Saved { frame, ..seen });
            self.last = Some(arrangement.to_owned());
        }
        *self != before
    }

    // Why: a reader never sees a half-written file: it goes to a temporary
    // file beside it that is moved over it.
    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let temporary = file.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(&temporary, file)
    }
}
