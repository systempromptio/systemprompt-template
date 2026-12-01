//! What a session's edits add to the window: the diff page in place of the
//! conversation, the reverted strip over the composer, and the revert and
//! rename dialogs in the window's layer.

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_views::frame::{
    DiffHost, SizeClass, diff_page, rename_dialog, revert_dialog, reverted_strip,
};

use super::super::{LiveApp, intents};

fn name_field(s: &mut LiveApp) -> &mut TextEdit {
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

#[must_use]
pub fn with_strip(app: &LiveApp, t: &Tokens, size: SizeClass, composer: El) -> El {
    if !app.is_reverted() {
        return composer;
    }
    col()
        .key("reverted-stack")
        .w_full()
        .child(reverted_strip(t, size, intents::frame))
        .child(composer)
}

pub fn dialogs(app: &LiveApp, t: &Tokens, layer: &mut Vec<El>) {
    revert_dialog(t, app.edits.confirm_revert.is_some(), intents::frame, layer);
    let renaming = app.edits.renaming.is_some();
    rename_dialog(
        t,
        renaming,
        &app.edits.name,
        name_field,
        intents::frame,
        layer,
    );
}
