//! What a session's edits add to the window: the diff page the working pane
//! shows for a changed file, and the revert and rename dialogs in the window's
//! layer.
//!
//! The reverted session's review takes the composer's place
//! (`super::super::slot`).

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::frame::{
    DiffHost, SizeClass, diff_page, rename_dialog_in, revert_dialog_in,
};

use super::super::{LiveApp, intents};

const fn name_field(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.edits.name
}

#[must_use]
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    let host = DiffHost {
        read: LiveApp::diff_page,
        send: intents::frame,
    };
    app.diff_page().map(|page| diff_page(t, page, host, size))
}

pub fn dialogs(app: &LiveApp, t: &Tokens, layer: &mut Vec<El>) {
    let asking = app.edits.confirm_revert.is_some();
    revert_dialog_in(t, asking, intents::frame, layer, app.locale);
    let renaming = app.edits.renaming.is_some().then_some(&app.edits.name);
    rename_dialog_in(t, (renaming, name_field), intents::frame, layer, app.locale);
}
