//! The folder a launch opens on: the saved project when the person chose it,
//! else the default work folder, made when missing.

use std::path::{Path, PathBuf};

use super::super::Prefs;
use super::super::projects::RECENT_PROJECTS;

pub const DEFAULT_FOLDER: &str = "systemprompt";

// Why: the project a launch opens on (replaces NF-37): the last window's
// project only when the person chose it (it is among the recent folders)
// or it is the default folder. A directory named on the command line, the
// home directory, or any folder the app merely came across never becomes
// the project; earlier builds adopted such folders and the engine then read
// all of them.
#[must_use]
pub fn first_project(
    saved: Option<PathBuf>,
    recent: &[PathBuf],
    home: &Path,
    default: &Path,
) -> Option<PathBuf> {
    saved.filter(|p| {
        p.is_dir() && p.as_path() != home && (p.as_path() == default || recent.contains(p))
    })
}

// Why: the work folder a first message lands in with no project chosen:
// `<Documents>/systemprompt`, under the home directory where the system
// names no Documents folder.
#[must_use]
pub fn default_folder(documents: Option<PathBuf>, home: &Path) -> PathBuf {
    documents
        .unwrap_or_else(|| home.to_path_buf())
        .join(DEFAULT_FOLDER)
}

// Why: the default folder, made when it is missing; none only when it
// cannot be made, and only then does a send fall back to the folder dialog.
#[must_use]
pub fn ensure_folder(folder: &Path) -> Option<PathBuf> {
    match std::fs::create_dir_all(folder) {
        Ok(()) if folder.is_dir() => Some(folder.to_path_buf()),
        Ok(()) => None,
        Err(error) => {
            tracing::warn!(
                %error,
                folder = %folder.display(),
                "the default work folder could not be made"
            );
            None
        },
    }
}

// Why: the project the window opens on, written into the prefs it starts
// from so it is the saved project and heads the recent folders, as a
// folder chosen in the switcher does.
pub fn launch_project(
    prefs: &mut Prefs,
    home: &Path,
    documents: Option<PathBuf>,
) -> Option<PathBuf> {
    let default = default_folder(documents, home);
    let project = first_project(prefs.project.take(), &prefs.recent_projects, home, &default)
        .or_else(|| ensure_folder(&default))?;
    prefs.recent_projects.retain(|known| *known != project);
    prefs.recent_projects.insert(0, project.clone());
    prefs.recent_projects.truncate(RECENT_PROJECTS);
    prefs.project = Some(project.clone());
    Some(project)
}
