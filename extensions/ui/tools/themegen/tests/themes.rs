//! Every theme under `extensions/ui/themes` reads as core's `ThemeDecl`,
//! resolves in both schemes and clears the contrast pair table (gate G3);
//! a pair the theme waives is allowed and printed. The css alias table tests
//! live in `alias`.
#![expect(clippy::print_stderr, reason = "a test helper fails by panicking")]

mod alias;
mod dynwork;
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use systemprompt_theme::{ThemeDecl, resolve, validate};

use crate::support::themes_dir;

fn theme_files() -> Result<Vec<PathBuf>, String> {
    let dir = themes_dir();
    let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path().join("theme.json");
        if path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

// Why: Every problem with one theme file, each line naming the file.
fn problems(path: &Path) -> Vec<String> {
    let at = path.display();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => return vec![format!("{at}: {e}")],
    };
    let decl: ThemeDecl = match serde_json::from_str(&text) {
        Ok(decl) => decl,
        Err(e) => return vec![format!("{at}: {e}")],
    };
    let mut found = Vec::new();
    // The directory is the theme's id, so a copied file cannot keep its old id.
    let dir_name = path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str());
    if dir_name != Some(decl.id.as_str()) {
        found.push(format!("{at}: id {} does not match its directory", decl.id));
    }
    match resolve(&decl) {
        Ok(theme) => {
            let report = validate(&theme);
            for waived in &report.waived {
                eprintln!(
                    "{at}: waived {} (measured {}, floor {})",
                    waived.shortfall, waived.shortfall.ratio, waived.floor
                );
            }
            found.extend(report.violations.iter().map(|v| format!("{at}: {v}")));
        },
        Err(e) => found.push(format!("{at}: {e}")),
    }
    found
}

#[test]
fn every_theme_resolves_and_clears_contrast() -> Result<(), String> {
    let files = theme_files()?;
    if files.is_empty() {
        return Err(format!("no theme.json under {}", themes_dir().display()));
    }
    let found: Vec<String> = files.iter().flat_map(|path| problems(path)).collect();
    if found.is_empty() {
        Ok(())
    } else {
        Err(found.join("\n"))
    }
}
