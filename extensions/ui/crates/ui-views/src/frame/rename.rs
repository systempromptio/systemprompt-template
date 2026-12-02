//! Renaming a session: the kit's dialog holding one text field, filled with
//! the session's title. Enter or Save keeps the new name, Escape or Cancel
//! leaves it; the host holds the field and which session is renamed.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::{Dispatch, FrameIntent, edit_strings as words, strings};

// Why: the rename dialog, drawn while `asking`, over the host's field.
#[expect(clippy::too_many_arguments, reason = "view parameters, to bundle")]
pub fn rename_dialog<S: 'static>(
    t: &Tokens,
    asking: bool,
    name: &TextEdit,
    field: fn(&mut S) -> &mut TextEdit,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    if !asking {
        return;
    }
    let input = TextFieldProps::new("rename-field", words::RENAME_FIELD)
        .labelless()
        .autofocus()
        .view_with(t, name, field, |input| {
            input.on_submit(move |state: &mut S, _| send(state, FrameIntent::ConfirmRename))
        })
        .w_full();
    Dialog::new("rename-session", words::RENAME_TITLE)
        .open(true)
        .child(input)
        .on_close(move |state: &mut S| send(state, FrameIntent::CancelRename))
        .action(
            DialogAction::new("rename-cancel", strings::CANCEL)
                .on_press(move |state: &mut S| send(state, FrameIntent::CancelRename)),
        )
        .action(
            DialogAction::new("rename-save", words::SAVE)
                .kind(ActionKind::Primary)
                .on_press(move |state: &mut S| send(state, FrameIntent::ConfirmRename)),
        )
        .build(t, layer);
}
