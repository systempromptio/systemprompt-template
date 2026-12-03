//! What the browser tells after a change: a document sent to the trash with
//! the way back, a write refused with the instance's cause, and the follow-up
//! an answer owes the listing (a folder made is renamed in place, a folder
//! changed is read again, the owners listed are named).

use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::browser::{BrowserNotice, Editing, NoticeVerb};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive::{DriveEffect, DriveProblem, words};
use super::super::super::destinations::drive_model::folder_row;
use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAnswer, DriveRequest};
use super::browser::id_of;
use super::browser_nav::refresh_folders;
use systemprompt_identifiers::DocumentId;

pub(super) fn fail(app: &mut LiveApp, verb: NoticeVerb, problem: DriveProblem) {
    app.drive.ui.browser.notice = Some(BrowserNotice::Failed {
        verb,
        cause: words(problem).to_owned(),
    });
}

// Why: a write this person's access does not allow is never sent; the
// notice says so rather than the press doing nothing.
pub(super) fn refuse(app: &mut LiveApp, verb: NoticeVerb) {
    fail(app, verb, DriveProblem::Failed(DriveFailure::Forbidden));
}

// Why: what one press of Trash did: the documents sent keep the way back
// even when others in the press were refused (they are counted beside them),
// and a press that sent none says why, a folder having no trash here.
pub(super) fn trashed(
    app: &mut LiveApp,
    done: Vec<(RowRef, String)>,
    (skipped, folders): (usize, bool),
) {
    let Some((_, name)) = done.first() else {
        if folders {
            fail(app, NoticeVerb::TrashFolder, DriveProblem::NoOpener);
        } else if skipped > 0 {
            refuse(app, NoticeVerb::Trash);
        }
        return;
    };
    let name = name.clone();
    let items = done.into_iter().map(|(row, _)| row).collect();
    app.drive.ui.browser.notice = Some(BrowserNotice::Trashed {
        items,
        name,
        skipped,
    });
}

// Why: a document the instance refused to trash, heard after the notice
// offered the way back: it leaves the way back and is counted, and only when
// none of the press went to the trash does the failure replace the notice.
fn trash_failed(app: &mut LiveApp, id: &DocumentId, problem: DriveProblem) {
    let notice = &mut app.drive.ui.browser.notice;
    if let Some(BrowserNotice::Trashed { items, skipped, .. }) = notice {
        items.retain(|row| row.0 != id.as_str());
        *skipped += 1;
        if !items.is_empty() {
            return;
        }
    }
    fail(app, NoticeVerb::Trash, problem);
}

// Why: the notice's one press asks the instance to bring back every document
// it names, and the listing takes each as its answer lands.
pub(super) fn undo(app: &mut LiveApp) {
    let Some(BrowserNotice::Trashed { items, .. }) = app.drive.ui.browser.notice.take() else {
        return;
    };
    for id in items.iter().filter_map(id_of) {
        app.push(Effect::DriveAction(DriveRequest::Untrash(id)));
    }
}

// Why: a folder just made starts in its rename field, named as the Drive
// names a new one, so the person types its name where it stands.
fn begin_rename(app: &mut LiveApp, row: RowRef, name: &str) {
    let ui = &mut app.drive.ui.browser;
    ui.rename = TextEdit::new(name.to_owned());
    ui.editing = Editing::Rename(row);
}

// Why: before the actions take an answer: a refusal is told, and a folder
// that changed is read again so the rows are the instance's.
pub(super) fn heard(app: &mut LiveApp, answer: &DriveAnswer) {
    match answer {
        DriveAnswer::Renamed {
            result: Err(problem),
            ..
        }
        | DriveAnswer::FolderRenamed {
            result: Err(problem),
            ..
        } => fail(app, NoticeVerb::Rename, *problem),
        DriveAnswer::Moved {
            result: Err(problem),
            ..
        }
        | DriveAnswer::FolderMoved {
            result: Err(problem),
            ..
        } => fail(app, NoticeVerb::Move, *problem),
        DriveAnswer::Trashed {
            id,
            result: Err(problem),
            ..
        } => trash_failed(app, id, *problem),
        DriveAnswer::Untrashed {
            result: Err(problem),
            ..
        }
        | DriveAnswer::Restored {
            result: Err(problem),
            ..
        } => fail(app, NoticeVerb::Restore, *problem),
        DriveAnswer::Restored { id, result: Ok(_) } => {
            if app.drive.open.as_ref().is_some_and(|o| &o.id == id) {
                app.push(Effect::Drive(DriveEffect::Preview(id.clone())));
            }
        },
        DriveAnswer::Copied {
            result: Err(problem),
            ..
        } => fail(app, NoticeVerb::Copy, *problem),
        DriveAnswer::FolderCreated {
            result: Err(problem),
        } => fail(app, NoticeVerb::NewFolder, *problem),
        DriveAnswer::FolderCreated { result: Ok(folder) } => {
            begin_rename(app, folder_row(&folder.id), &folder.name);
            refresh_folders(app);
        },
        DriveAnswer::FolderRenamed { .. } | DriveAnswer::FolderMoved { .. } => {
            refresh_folders(app);
        },
        _ => {},
    }
}

// Why: after the actions took an answer: the owners of the documents it
// listed are named, each asked for once.
pub(super) fn after(app: &mut LiveApp) {
    let users = app.drive.actions.unnamed_owners();
    if !users.is_empty() {
        app.push(Effect::DriveAction(DriveRequest::Owners(users)));
    }
}
