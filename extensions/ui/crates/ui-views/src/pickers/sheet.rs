//! The Compact bottom sheet the docks and the pickers stand on: edge to
//! edge, a grabber in a touch-sized row on its top edge, and an open
//! fraction held in the caller's `DrawerState`, which a drag down moves and
//! a release settles on one spring. It is the kit drawer's pattern turned to
//! the bottom edge; the kit's drawer has side edges only.

use systemprompt_ui_components::drawer::DrawerState;
use systemprompt_ui_components::shortcut::Keycaps;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, Tx, col, el, row};
use systemprompt_ui_components::typography;

// Why: the grabber's row is a touch target even though the pill is thin,
// so a thumb finds the edge to drag.
pub(crate) fn grabber(t: &Tokens, key: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    col()
        .key(key.to_owned())
        .w_full()
        .min_h(crate::frame::hit_target(t, size))
        .center()
        .a11y_hidden()
        .child(
            el().key("grabber-pill")
                .w(s.xl)
                .h(s.xxs)
                .radius(t.layout.radius_full)
                .fill(t.kit.c.border_base),
        )
}

// Why: the sheet sits lower by the share of its travel the drag has taken
// it; a finger moves it on the press spring, a release on the disclosure
// one, as the drawer does.
pub(crate) fn follow(t: &Tokens, sheet: El, state: &DrawerState, travel: f32) -> El {
    let spring = if state.is_dragging() {
        t.motion.press
    } else {
        t.motion.disclosure
    };
    sheet
        .offset(t.layout.space.none, (1.0 - state.fraction()) * travel)
        .offset_motion(spring)
}

// Why: a drag down the grabber moves the sheet; on release it settles open
// or closed by where the drag would reach, and `settled` hears which.
pub(crate) fn draggable<S: 'static, T: 'static>(
    handle: El,
    lens: fn(&mut S) -> &mut T,
    sheet: fn(&mut T) -> &mut DrawerState,
    travel: f32,
    settled: impl Fn(&mut S, bool, &mut Tx) + 'static,
) -> El {
    handle.on_drag(move |st: &mut S, d: &mut Drag, tx: &mut Tx| {
        let held = sheet(lens(st));
        if d.phase == Phase::Down {
            d.data = held.fraction();
        }
        held.drag_to(d.data - d.dy / travel.max(1.0));
        if d.phase == Phase::Up {
            held.release();
            let open = held.is_open();
            settled(st, open, tx);
        }
    })
}

// Why: the keys that act here as the kit's keycaps in platform notation,
// each beside a word in the meta role; hidden from readers, since every
// control names its own key.
pub(crate) fn hints(t: &Tokens, size: SizeClass, key: &str, hints: &[(&str, &str)]) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .gap(s.md)
        .center_y()
        .a11y_hidden()
        .children(hints.iter().map(|(binding, what)| {
            row()
                .gap(s.xxs)
                .center_y()
                .child(Keycaps::new(*binding).build(t))
                .child(typography::meta(t, size, *what))
        }))
}
