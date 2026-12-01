//! The switch a settings row draws: a track in the send fill when on and
//! the idle fill when off, with the thumb at the matching end. It is the
//! picture of the row's state; the row itself is the control, with the
//! switch role and its checked state, so the whole row is the target.

use crate::contrast::{self, first_reaching};
use crate::theme::Tokens;
use crate::theme::rune::{El, el, row};

#[must_use]
pub fn toggle(t: &Tokens, on: bool) -> El {
    let p = &t.phone;
    let s = &t.layout.space;
    let thumb = s.lg;
    let track = if on { p.send_fill } else { p.pressed };
    let ink = first_reaching(
        &[p.send_fg, t.kit.c.text_inverse, p.sheet],
        p.send_fill,
        contrast::NON_TEXT,
    );
    let mut bar = row()
        .key("toggle")
        .w(s.xxl + s.xxs)
        .h(thumb + s.xxs + s.xxs)
        .padding(s.xxs)
        .center_y()
        .radius(t.layout.radius_full)
        .fill(track)
        .a11y_hidden();
    if on {
        bar = bar.justify_end();
    }
    bar.child(
        el().key("thumb")
            .size(thumb, thumb)
            .radius(t.layout.radius_full)
            .fill(ink),
    )
}
