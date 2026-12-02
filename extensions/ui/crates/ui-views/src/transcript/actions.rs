//! A message's quiet actions, under it on a desktop: Copy, shown while the
//! pointer or keyboard focus is on the message, which reads Copied for a
//! moment after it is pressed, and on a settled user message Revert to
//! here, which the host confirms before anything is undone.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::strings::TranscriptWords as W;
use super::{Dispatch, RowRef, TranscriptIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::look;

pub(super) fn message_actions<S: 'static>(
    t: &Tokens,
    (l, key): (Locale, &str),
    (copied, revertible): (bool, bool),
    send: Dispatch<S>,
) -> El {
    let target = RowRef(key.to_owned());
    let (glyph, label) = if copied {
        (&glyphs::CHECK, W::Copied.text(l))
    } else {
        (&glyphs::COPY, W::Copy.text(l))
    };
    let copy_target = target.clone();
    let button = IconButtonProps::new(format!("copy-{key}"), glyph, label)
        .kind(IconButtonKind::Ghost)
        .size(ButtonSize::Small)
        .pressed(copied)
        .view(t, move |state: &mut S| {
            send(state, TranscriptIntent::CopyMessage(copy_target.clone()));
        });
    let bar = row()
        .key("message-actions")
        .role("toolbar")
        .label(W::MessageActions.text(l))
        .gap(t.layout.space.xxs)
        .center_y()
        .child(look::tip(button, label, None));
    let bar = if revertible {
        bar.child(
            ButtonProps::new(format!("revert-{key}"), W::RevertToHere.text(l))
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, TranscriptIntent::RevertTo(target.clone()));
                }),
        )
    } else {
        bar
    };
    bar.group_opacity(if copied { 1.0 } else { 0.0 }, 1.0)
}
