//! The name menu's Rename and Move, handed to the Drive browser's own rename
//! field and folder picker through the section.

use systemprompt_ui_views::drive::browser::BrowserIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;
use super::browser_intents::browser;
use super::workspace_intents::close;

// Why: the document closes to the Drive, where its row takes the edit.
pub(super) fn place(app: &mut LiveApp, moving: bool) {
    let Some(row) = app.drive.open.as_ref().map(|o| RowRef(o.id.to_string())) else {
        return;
    };
    close(app);
    let intent = if moving {
        BrowserIntent::Move(row)
    } else {
        BrowserIntent::Rename(row)
    };
    browser(app, intent);
}
