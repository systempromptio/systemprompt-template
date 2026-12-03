//! The install id the staged rollout buckets this install by.
//!
//! One random UUID is made the first time and kept in a file under the app's
//! data directory; it is never derived from the person or the account, and
//! a file that does not read as one is replaced.

use std::path::{Path, PathBuf};

use uuid::Uuid;

pub const INSTALL_ID_FILE: &str = "install-id";

#[must_use]
pub fn path(root: &Path) -> PathBuf {
    root.join(INSTALL_ID_FILE)
}

pub fn load_or_make(file: &Path) -> std::io::Result<Uuid> {
    if let Ok(text) = std::fs::read_to_string(file)
        && let Ok(id) = Uuid::parse_str(text.trim())
    {
        return Ok(id);
    }
    let id = Uuid::new_v4();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, id.hyphenated().to_string())?;
    Ok(id)
}
