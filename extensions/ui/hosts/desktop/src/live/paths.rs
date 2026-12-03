//! Every file the live app keeps, under the brand's data root:
//!
//! the session store and the accounts the old shell kept (same names, so a
//! sign-in made there carries over), and the window and the unsent drafts this
//! host saves when it quits.

use std::io;
use std::path::{Path, PathBuf};

const STORE_FILE: &str = "sessions.db";
const ACCOUNTS_FILE: &str = "accounts.json";
const WINDOW_FILE: &str = "desktop-window.json";
const DRAFTS_FILE: &str = "desktop-drafts.json";
const DEVICE_SESSIONS_DIR: &str = "device-sessions";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePaths {
    pub root: PathBuf,
    pub home: PathBuf,
    pub data: PathBuf,
    pub config: PathBuf,
    pub cache: PathBuf,
    pub state: PathBuf,
    pub tmp: PathBuf,
    // Why: the journals and the control cursor of the sessions this device
    // publishes to the instance.
    pub device_sessions: PathBuf,
}

impl LivePaths {
    #[must_use]
    pub fn under(root: PathBuf, home: PathBuf) -> Self {
        Self {
            data: root.join("data"),
            config: root.join("config"),
            cache: root.join("cache"),
            state: root.join("state"),
            tmp: root.join("tmp"),
            device_sessions: root.join("state").join(DEVICE_SESSIONS_DIR),
            root,
            home,
        }
    }

    pub fn ensure(&self) -> io::Result<()> {
        for dir in [
            &self.data,
            &self.config,
            &self.cache,
            &self.state,
            &self.tmp,
            &self.device_sessions,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    #[must_use]
    pub fn engine(&self) -> systemprompt_engine::config::Paths {
        systemprompt_engine::config::Paths {
            home: self.home.clone(),
            data: self.data.clone(),
            config: self.config.clone(),
            cache: self.cache.clone(),
            state: self.state.clone(),
            tmp: self.tmp.clone(),
        }
    }

    #[must_use]
    pub fn store_file(&self) -> PathBuf {
        self.data.join(STORE_FILE)
    }

    #[must_use]
    pub fn accounts_file(&self) -> PathBuf {
        self.state.join(ACCOUNTS_FILE)
    }

    #[must_use]
    pub fn window_file(&self) -> PathBuf {
        self.state.join(WINDOW_FILE)
    }

    #[must_use]
    pub fn drafts_file(&self) -> PathBuf {
        self.state.join(DRAFTS_FILE)
    }
}

// Why: a reader never sees a half-written file: it goes to a temporary file
// beside it, named afresh for each write so two saves at once never share
// one, and is moved over it.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4().simple()));
    std::fs::write(&temporary, bytes)?;
    if let Err(error) = std::fs::rename(&temporary, path) {
        // Why: discard-ok: a temporary file that cannot be removed is only litter.
        let _left = std::fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}
