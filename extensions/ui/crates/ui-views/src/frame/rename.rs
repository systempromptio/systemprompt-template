//! Renaming a session: the kit's dialog holding one text field, filled with
//! the session's title. Enter or Save keeps the new name, Escape or Cancel
//! leaves it; the host holds the field and which session is renamed.

use crate::frame::edit_strings::EditWords;
use crate::frame::strings::FrameWords;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::{Dispatch, FrameIntent};

// Why: the rename dialog, drawn while `asking` holds the host's field.
pub fn rename_dialog<S: 'static>(
    t: &Tokens,
    asking: Option<&TextEdit>,
    field: fn(&mut S) -> &mut TextEdit,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    rename_dialog_in(t, (asking, field), send, layer, Locale::En);
}

// Why: as [`rename_dialog`], in the person's language.
pub fn rename_dialog_in<S: 'static>(
    t: &Tokens,
    (asking, field): (Option<&TextEdit>, fn(&mut S) -> &mut TextEdit),
    send: Dispatch<S>,
    layer: &mut Vec<El>,
    locale: Locale,
) {
    let Some(name) = asking else {
        return;
    };
    let input = TextFieldProps::new("rename-field", EditWords::RenameField.text(locale))
        .labelless()
        .autofocus()
        .view_with(t, name, field, |input| {
            input.on_submit(move |state: &mut S, _| send(state, FrameIntent::ConfirmRename))
        })
        .w_full();
    Dialog::new("rename-session", EditWords::RenameTitle.text(locale))
        .open(true)
        .child(input)
        .on_close(move |state: &mut S| send(state, FrameIntent::CancelRename))
        .action(
            DialogAction::new("rename-cancel", FrameWords::Cancel.text(locale))
                .on_press(move |state: &mut S| send(state, FrameIntent::CancelRename)),
        )
        .action(
            DialogAction::new("rename-save", EditWords::Save.text(locale))
                .kind(ActionKind::Primary)
                .on_press(move |state: &mut S| send(state, FrameIntent::ConfirmRename)),
        )
        .build(t, layer);
}
