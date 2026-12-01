//! Renaming a session: the kit's dialog holding one text field, filled with
//! the session's title. Enter or Save keeps the new name, Escape or Cancel
//! leaves it; the host holds the field and which session is renamed.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};
use systemprompt_ui_components::theme::rune_kit::TextInput;

use super::{Dispatch, FrameIntent, edit_strings as words, strings};

// Why: the rename dialog, drawn while `asking`, over the host's field.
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
    let input = TextInput::new(name)
        .label(words::RENAME_FIELD)
        .width(None)
        .on_edit(field)
        .on_submit(move |state: &mut S, _| send(state, FrameIntent::ConfirmRename))
        .build(&t.kit)
        .key("rename-field")
        .w_full()
        .autofocus();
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
