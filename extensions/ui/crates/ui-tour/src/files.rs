//! The files a tour writes and the expectation files no subject reads.

use std::fs;
use std::path::{Path, PathBuf};

// JSON: the accessibility tree is the toolkit's own JSON dump.
use serde_json::Value;

use crate::cell::Cell;
use crate::error::TourError;
use crate::expect::SUFFIX;

pub fn write_tree(dir: &Path, cell: Cell, tree: &Value) -> Result<(), TourError> {
    fs::create_dir_all(dir).map_err(TourError::io(dir))?;
    let path = dir.join(format!("{}.a11y.json", cell.name()));
    let text = serde_json::to_string_pretty(tree).map_err(TourError::json(&path))?;
    fs::write(&path, text + "\n").map_err(TourError::io(&path))
}

fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, found);
        } else if path.to_string_lossy().ends_with(SUFFIX) {
            found.push(path);
        }
    }
}

// Why: an expectation without a subject would pass forever unread, so it
// fails the tour until it is deleted.
pub fn stale(dir: &Path, known: &[PathBuf]) -> Vec<String> {
    let mut found = Vec::new();
    files(dir, &mut found);
    found
        .into_iter()
        .filter(|p| !known.contains(p))
        .map(|p| format!("{}: nothing has this expectation; delete it", p.display()))
        .collect()
}
