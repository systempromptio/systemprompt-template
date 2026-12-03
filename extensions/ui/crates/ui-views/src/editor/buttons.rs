//! The chrome's small text buttons: the table tools, the status line's
//! retry and source switch, the caret menus' rows.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::{EditorIntent, Send};
use crate::drive::touch_target;
use crate::look;

pub(super) fn tool<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, size): (bool, SizeClass),
    (send, intent): (Send<S>, EditorIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size).max(touch_target(t, size)))
}

pub(super) const fn toggled(on: bool) -> ButtonKind {
    if on {
        ButtonKind::Secondary
    } else {
        ButtonKind::Ghost
    }
}
