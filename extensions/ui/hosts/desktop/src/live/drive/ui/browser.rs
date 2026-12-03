//! The Drive browser's verbs carried out on the live state: a scope shown and
//! read, a row opened, renamed or moved, a link copied, an upload retried.
//! Each write goes to the actions, which offer it only while this person's
//! access allows it; a write they refuse is told as a notice, never dropped.

use systemprompt_harness::client::screen::drive::web_link;
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::DriveScope;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::browser::{
    BrowserScope, Editing, FolderChoice, NoticeVerb, ROOT_ROW,
};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive_model::{Picked, folder_row, picked};
use super::super::super::{Effect, LiveApp, work};
use super::super::actions::{DriveRequest, UploadTicket};
use super::browser_nav::{enter, folder_of, refresh_folders, searching};
use super::browser_notice::{refuse, trashed};

pub(crate) use super::browser_rows::page;

// Why: a folder's row is not a document's, so it names no document.
pub(super) fn id_of(row: &RowRef) -> Option<DocumentId> {
    if matches!(picked(row), Some(Picked::Folder(_))) {
        return None;
    }
    DocumentId::try_new(row.0.clone()).ok()
}

pub(super) fn send(app: &mut LiveApp, request: Option<DriveRequest>) {
    if let Some(request) = request {
        app.push(Effect::DriveAction(request));
    }
}

fn scope_of(scope: &BrowserScope) -> (DriveScope, Option<DocumentFolderId>) {
    match scope {
        BrowserScope::Shared => (DriveScope::Shared, None),
        BrowserScope::Recent => (DriveScope::Recent, None),
        BrowserScope::Folder { id, .. } => (DriveScope::Folder, folder_of(id)),
        BrowserScope::Mine | BrowserScope::Conversation { .. } => (DriveScope::Mine, None),
    }
}

// Why: the scope the browser shows asked for afresh with its folders, the
// watch's read too; a search in the field is asked again rather than the
// scope, so a read on the watch's cadence never replaces its matches.
pub(crate) fn list(app: &mut LiveApp) {
    app.drive.ui.browser.listing = true;
    refresh_folders(app);
    let (scope, folder) = scope_of(&app.drive.ui.browser.scope);
    let request = if searching(app) {
        let text = app.drive.ui.browser.search.text.trim().to_owned();
        let scope = if scope == DriveScope::Folder {
            DriveScope::Mine
        } else {
            scope
        };
        app.drive.actions.search(text, scope)
    } else {
        app.drive.actions.list(scope, folder)
    };
    app.push(Effect::DriveAction(request));
}

pub(super) fn show(app: &mut LiveApp, scope: BrowserScope) {
    let ui = &mut app.drive.ui.browser;
    ui.scope = scope;
    ui.selected.clear();
    ui.editing = Editing::Idle;
    ui.search.clear();
    list(app);
}

pub(super) fn mover(app: &mut LiveApp, items: Vec<RowRef>) {
    // Why: a folder cannot be moved into itself.
    let moving: Vec<DocumentFolderId> = items.iter().filter_map(folder_of).collect();
    let folders = app
        .drive
        .actions
        .folder_choices()
        .into_iter()
        .filter(|(id, _, _)| !moving.contains(id))
        .map(|(id, name, depth)| FolderChoice {
            id: folder_row(&id),
            name,
            depth,
        })
        .collect();
    app.drive.ui.browser.editing = Editing::Move { items, folders };
}

// Why: where the mover puts the rows; the root is no folder, so a request
// names it by naming none.
enum Destination {
    Root,
    Folder(DocumentFolderId),
}

impl Destination {
    fn folder(self) -> Option<DocumentFolderId> {
        match self {
            Self::Root => None,
            Self::Folder(id) => Some(id),
        }
    }
}

fn destination(folder: &RowRef) -> Option<Destination> {
    if folder.as_str() == ROOT_ROW {
        return Some(Destination::Root);
    }
    folder_of(folder).map(Destination::Folder)
}

pub(super) fn move_to(app: &mut LiveApp, folder: &RowRef) {
    let Editing::Move { items, .. } = std::mem::take(&mut app.drive.ui.browser.editing) else {
        return;
    };
    // Why: every choice the mover offers is the root or a folder, so a row
    // naming neither moves nothing rather than moving to the root.
    let to = match destination(folder) {
        Some(Destination::Root) => None,
        Some(Destination::Folder(id)) => Some(id),
        None => {
            tracing::warn!(row = %folder.0, "the chosen place is neither a folder nor the root");
            return;
        },
    };
    let to = to.folder();
    for row in &items {
        if let Some(id) = folder_of(row) {
            let can = app
                .drive
                .actions
                .find_folder(&id)
                .is_some_and(|f| app.drive.actions.is_me(&f.owner_user_id));
            if can {
                app.push(Effect::DriveAction(DriveRequest::MoveFolder {
                    id,
                    to: to.clone(),
                }));
            } else {
                refuse(app, NoticeVerb::Move);
            }
        } else if let Some(id) = id_of(row) {
            match app.drive.actions.move_to(&id, to.clone()) {
                Some(request) => app.push(Effect::DriveAction(request)),
                None => refuse(app, NoticeVerb::Move),
            }
        }
    }
}

pub(super) fn rename(app: &mut LiveApp, row: &RowRef) {
    let actions = &app.drive.actions;
    let name = folder_of(row)
        .map_or_else(
            || {
                actions
                    .items
                    .iter()
                    .find(|i| i.id.as_str() == row.0)
                    .map(|i| i.name.clone())
            },
            |id| actions.find_folder(&id).map(|f| f.name.clone()),
        )
        .unwrap_or_default();
    let ui = &mut app.drive.ui.browser;
    ui.rename = TextEdit::new(name);
    ui.editing = Editing::Rename(row.clone());
    ui.menu = None;
}

// Why: an empty name keeps the field open, as nothing can take it as a name;
// any other name is asked of the instance and shown at once, and a refusal
// puts the old name back and says why.
pub(super) fn save_rename(app: &mut LiveApp) {
    let Editing::Rename(row) = app.drive.ui.browser.editing.clone() else {
        return;
    };
    let name = app.drive.ui.browser.rename.text.trim().to_owned();
    if name.is_empty() {
        return;
    }
    app.drive.ui.browser.editing = Editing::Idle;
    if let Some(id) = folder_of(&row) {
        let actions = &mut app.drive.actions;
        if actions.rename_folder(&id, &name) {
            app.push(Effect::DriveAction(DriveRequest::RenameFolder { id, name }));
        } else {
            refuse(app, NoticeVerb::Rename);
        }
    } else if let Some(id) = id_of(&row) {
        match app.drive.actions.rename(&id, &name) {
            Some(request) => app.push(Effect::DriveAction(request)),
            None => refuse(app, NoticeVerb::Rename),
        }
    }
}

pub(super) fn open(app: &mut LiveApp, row: &RowRef) {
    if let Some(id) = folder_of(row) {
        enter(app, &id);
        return;
    }
    let Some(doc) = app
        .drive
        .actions
        .items
        .iter()
        .find(|i| i.id.as_str() == row.0)
    else {
        return;
    };
    let subject = WorkSubject::Document {
        id: doc.id.to_string(),
        title: doc.name.clone(),
    };
    work::work(app, WorkIntent::Open(subject));
}

pub(super) fn copy_link(app: &mut LiveApp, row: &RowRef) {
    let (Some(id), Some(account)) = (id_of(row), app.accounts.active_account()) else {
        return;
    };
    let link = web_link(&account.url, Some(&id));
    app.push(Effect::Copy(link));
}

pub(super) fn ticket(row: &RowRef) -> Option<UploadTicket> {
    row.0.parse().ok().map(UploadTicket)
}

pub(super) fn retry_upload(app: &mut LiveApp, row: &RowRef) {
    let Some(ticket) = ticket(row) else {
        return;
    };
    let uploads = &mut app.drive.actions.uploads;
    let Some(at) = uploads.items.iter().position(|i| i.ticket == ticket) else {
        return;
    };
    let old = uploads.items.remove(at);
    for job in uploads.enqueue(&[old.path], old.folder.as_ref(), None) {
        app.push(Effect::DriveUpload(job));
    }
}

// Why: a document moved to the trash leaves the listing at once, and the
// notice offers the one press that brings it back; the instance has no trash
// for a folder, so a folder in the press is refused with that said.
pub(super) fn trash_rows(app: &mut LiveApp, rows: Vec<RowRef>) {
    let mut done = Vec::new();
    let (mut skipped, mut folders) = (0, false);
    for row in rows {
        let Some(id) = id_of(&row) else {
            skipped += 1;
            folders = true;
            continue;
        };
        let name = app
            .drive
            .actions
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.name.clone())
            .unwrap_or_default();
        match app.drive.actions.trash(&id) {
            Some(request) => {
                app.push(Effect::DriveAction(request));
                done.push((row, name));
            },
            None => skipped += 1,
        }
    }
    trashed(app, done, (skipped, folders));
}
