//! What a person approved, kept outside the plan folder (the extension's
//! state), where an agent's edits to the plan do not reach.

use std::fs;
use std::path::{Path, PathBuf};

use super::Approval;
use crate::store::{PlanError, PlanErrorKind, write_atomic};

const APPROVALS: &str = "approvals";

// Why: a stable name for a plan folder, the same across releases (FNV-1a).
fn key(dir: &Path) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in dir.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn file(state: &Path, dir: &Path) -> PathBuf {
    state.join(APPROVALS).join(format!("{}.json", key(dir)))
}

pub fn load_approval(state: &Path, dir: &Path) -> Option<Approval> {
    let text = fs::read_to_string(file(state, dir)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_approval(state: &Path, dir: &Path, approval: &Approval) -> Result<(), PlanError> {
    let path = file(state, dir);
    let text = serde_json::to_string_pretty(approval)
        .map_err(|error| PlanError::new(&path, PlanErrorKind::Io, &error))?;
    write_atomic(&path, &text)
}
