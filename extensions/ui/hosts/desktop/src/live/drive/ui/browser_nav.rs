//! Folders in the browser: one opened from its row or from the path, left by
//! the way up, made new, and its level read afresh with the listing. A scope
//! that is a folder keeps its row's own id, so the path and the rows name a
//! folder the same way.

use systemprompt_identifiers::DocumentFolderId;
use systemprompt_ui_views::drive::browser::{BrowserScope, untitled_folder};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive_model::{Picked, folder_row, picked};
use super::super::super::{Effect, LiveApp};
use super::super::actions::DriveRequest;
use super::browser::show;

#[must_use]
pub(super) fn folder_of(row: &RowRef) -> Option<DocumentFolderId> {
    match picked(row)? {
        Picked::Folder(raw) => DocumentFolderId::try_new(raw.to_owned()).ok(),
        Picked::Root | Picked::Document(_) => None,
    }
}

#[must_use]
pub(super) fn searching(app: &LiveApp) -> bool {
    !app.drive.ui.browser.search.text.trim().is_empty()
}

pub(super) fn enter(app: &mut LiveApp, id: &DocumentFolderId) {
    let name = app
        .drive
        .actions
        .find_folder(id)
        .map(|f| f.name.clone())
        .unwrap_or_default();
    show(
        app,
        BrowserScope::Folder {
            id: folder_row(id),
            name,
        },
    );
}

// Why: up from a folder is its parent, or the Drive's root when the parent
// is the root or has not been read.
pub(super) fn up(app: &mut LiveApp) {
    let BrowserScope::Folder { id, .. } = &app.drive.ui.browser.scope else {
        return;
    };
    let parent = folder_of(id)
        .and_then(|open| app.drive.actions.find_folder(&open).cloned())
        .and_then(|f| f.parent_id);
    match parent {
        Some(parent) => enter(app, &parent),
        None => show(app, BrowserScope::Mine),
    }
}

// Why: a new folder is made in the folder shown, or at the Drive's root from
// Mine; from a scope that is not a place to keep documents, Mine is shown
// first so the folder appears where the person can see it.
pub(super) fn new_folder(app: &mut LiveApp) {
    let parent = match &app.drive.ui.browser.scope {
        BrowserScope::Folder { id, .. } => folder_of(id),
        BrowserScope::Mine => None,
        _ => {
            show(app, BrowserScope::Mine);
            None
        },
    };
    let name = untitled_folder(app.locale).to_owned();
    app.push(Effect::DriveAction(DriveRequest::CreateFolder {
        name,
        parent,
    }));
}

// Why: the folders directly in the place shown, read beside its listing so a
// folder made or given a new name elsewhere shows without the person leaving.
pub(super) fn refresh_folders(app: &mut LiveApp) {
    if searching(app) {
        return;
    }
    let parent = match &app.drive.ui.browser.scope {
        BrowserScope::Mine => Some(None),
        BrowserScope::Folder { id, .. } => folder_of(id).map(Some),
        _ => None,
    };
    if let Some(parent) = parent {
        app.push(Effect::DriveAction(DriveRequest::Subfolders(parent)));
    }
}
