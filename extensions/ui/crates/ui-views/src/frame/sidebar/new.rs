//! New session, the sidebar's primary action: the kit's neutral button at
//! the theme's control height with the plus glyph and its label. Its keys
//! are in its tooltip, never inside it.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::{Button, ButtonVariant, ControlSize, glyphs};

use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, strings, tip};
use crate::composer::INPUT_KEY;

pub(super) fn new_session<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    // Why: one filled accent action per screen, and that is the composer's
    // Send: New session is the secondary box, a fill and an edge off the
    // panel. The kit makes a pressable button focusable; the frame's own
    // press below replaces this one to move focus as well.
    let mut built = Button::new(strings::NEW_SESSION)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .icon(&glyphs::PLUS)
        .on_press(move |state: &mut S| send(state, FrameIntent::NewSession))
        .build(&t.kit)
        .fill(systemprompt_ui_components::button::secondary_fill(t))
        .border(
            systemprompt_ui_components::layout::edge(t),
            t.kit.c.border_muted,
        )
        .key("new-session")
        .w_full();
    if size.is_compact() {
        built = built.min_h(hit_target(t, size));
    }
    let built = built.on_press_tx(move |state: &mut S, tx| {
        send(state, FrameIntent::NewSession);
        // Why: a new session is for typing in; its composer takes focus.
        let ring = tx.focus_visible();
        tx.focus_when_shown(INPUT_KEY, ring);
    });
    row()
        .key("new-session-row")
        .w_full()
        .px(s.xs)
        .pb(s.xs)
        .child(tip(built, strings::NEW_SESSION, &FrameIntent::NewSession))
}
