//! The name menu's Rename and Move, handed to the Drive browser's own rename
//! field and folder picker, and a revision restored from History.

use systemprompt_identifiers::DocumentRevisionId;
use systemprompt_ui_sections::drive::NoticeTitle;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::drive::browser::BrowserIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::destinations::drive;
use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAbility, DriveRequest};
use super::browser_intents::browser;
use super::browser_notice::refuse;

// Why: the document closes to the Drive, where its row takes the edit.
pub(super) fn place(app: &mut LiveApp, moving: bool) {
    let Some(row) = app.drive.open.as_ref().map(|o| RowRef(o.id.to_string())) else {
        return;
    };
    drive::intent(app, DriveIntent::ClosePreview);
    let intent = if moving {
        BrowserIntent::Move(row)
    } else {
        BrowserIntent::Rename(row)
    };
    browser(app, intent);
}

// Why: the restore goes against the head the reader saw, so an edit landed
// since is refused rather than overwritten.
pub(super) fn restore(app: &mut LiveApp, row: &RowRef) {
    let Some(open) = app.drive.open.as_ref() else {
        return;
    };
    let id = open.id.clone();
    let head = open
        .read
        .as_ref()
        .and_then(|r| r.detail.as_ref().ok())
        .map(|d| d.head.id.clone());
    if !app
        .drive
        .actions
        .abilities(&id)
        .allows(DriveAbility::Restore)
    {
        refuse(app, NoticeTitle::NotRestored);
        return;
    }
    let Ok(revision) = DocumentRevisionId::try_new(row.0.clone()) else {
        return;
    };
    app.push(Effect::DriveAction(DriveRequest::Restore {
        id,
        revision,
        head,
        context: None,
    }));
}
