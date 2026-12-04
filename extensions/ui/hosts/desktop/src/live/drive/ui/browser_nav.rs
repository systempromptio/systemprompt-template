//! Moving about the browser through the section: a row opened (a folder
//! entered, a crumb of the path taken back, a document opened in the
//! workspace) and a new folder made where the person can see it.

use systemprompt_ui_sections::drive::DriveIntent;
use systemprompt_ui_sections::drive::model::DriveScope;
use systemprompt_ui_views::drive::browser::{DocType, ROOT_ROW};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::browser::{create, go, open_document};

// Why: a crumb names a folder on the path, the root none; a row opened
// leaves the selection: a folder is entered, and a document opens in the
// window's workspace, as every document the window opens does.
pub(super) fn open(app: &mut LiveApp, row: RowRef) {
    let s = &app.drive.section;
    if row.as_str() == ROOT_ROW {
        return go(app, [DriveIntent::OpenCrumb(None)]);
    }
    if s.trail.iter().any(|crumb| crumb.id == row) {
        return go(app, [DriveIntent::OpenCrumb(Some(row))]);
    }
    let Some(entry) = s.entry(&row).cloned() else {
        return;
    };
    let leave = s.is_selecting().then_some(DriveIntent::ClearSelection);
    if entry.is_folder() {
        go(app, leave.into_iter().chain([DriveIntent::Open(row)]));
    } else {
        go(app, leave);
        open_document(app, row.as_str(), &entry.name);
    }
}

// Why: a new folder is made in the folder shown, or at the Drive's root
// from Mine; from a scope that is not a place to keep documents, Mine is
// shown first so the folder appears where the person can see it.
pub(super) fn new_folder(app: &mut LiveApp) {
    let s = &app.drive.section;
    if s.trail.is_empty() && s.scope != DriveScope::Mine {
        go(app, [DriveIntent::Show(DriveScope::Mine)]);
    }
    create(app, None, DocType::Folder);
}
