//! Reverting a session to before one of its messages, and the way back.
//! The confirmation says what is dropped: that message and every later one,
//! and the file changes they made. While the session stays reverted a one
//! line strip above the composer says so, with Restore; the engine makes
//! the revert final when the next message is sent, and the strip goes then.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{Dispatch, FrameIntent, SizeClass, edit_strings as words, row_height, strings};

// Why: the confirmation a revert waits on, drawn while `asking`.
pub fn revert_dialog<S: 'static>(t: &Tokens, asking: bool, send: Dispatch<S>, layer: &mut Vec<El>) {
    Dialog::new("revert-session", words::REVERT_TITLE)
        .open(asking)
        .description(words::REVERT_BODY)
        .on_close(move |state: &mut S| send(state, FrameIntent::CancelRevert))
        .action(
            DialogAction::new("revert-cancel", strings::CANCEL)
                .on_press(move |state: &mut S| send(state, FrameIntent::CancelRevert)),
        )
        .action(
            DialogAction::new("revert-confirm", words::REVERT)
                .kind(ActionKind::Primary)
                .on_press(move |state: &mut S| send(state, FrameIntent::ConfirmRevert)),
        )
        .build(t, layer);
}

// Why: the strip above the composer while the session is reverted.
#[must_use]
pub fn reverted_strip<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let restore = ButtonProps::new("reverted-restore", words::RESTORE)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| send(state, FrameIntent::Unrevert));
    row()
        .key("reverted-strip")
        .role("status")
        .label(words::REVERTED)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .child(
            text(words::REVERTED)
                .key("reverted-note")
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_muted)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(restore)
}
