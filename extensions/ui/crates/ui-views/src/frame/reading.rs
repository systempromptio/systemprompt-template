//! The reading column: the centred measure the conversation is set in, with
//! the composer docked at its foot, and the gutter that keeps it off a
//! phone's edges.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::strings;

// Why: the reading column's widest line, 720 pt in rows of the theme's
// 32 pt row, a comfortable measure for the conversation's prose. The frame
// owns the measure; the transcript and the composer fill it edge to edge.
const READING_IN_ROWS: f32 = 22.5;

// Why: under the tab strip, with no sidebar beside it, the column takes a
// wider measure, 1080 pt in the theme's 32 pt rows, the width a desktop
// coding tool sets its conversation in.
const WIDE_IN_ROWS: f32 = 33.75;

pub(super) fn measure(t: &Tokens, wide: bool) -> f32 {
    t.layout.row * if wide { WIDE_IN_ROWS } else { READING_IN_ROWS }
}

// Why: a phone's reading column keeps at least 16 pt from the screen's
// edges whatever spacing step the brand declares (Graphite's md is 8 pt),
// so text never runs to the material.
const PHONE_GUTTER: f32 = 16.0;

pub(super) fn phone_gutter(t: &Tokens) -> f32 {
    t.layout.space.md.max(PHONE_GUTTER)
}

// Why: the conversation is a centred column of a reading measure, with the
// composer docked at its foot; on the home state `main` is the empty
// session (the greeting, the composer and its suggestions), centred in the
// page. `gutter` keeps the column off the surface's edges.
pub(super) fn reading(
    t: &Tokens,
    home: bool,
    main: El,
    composer: Option<El>,
    gutter: f32,
    width: f32,
) -> El {
    let s = &t.layout.space;
    let mut column = col()
        .key("reading")
        .role("group")
        .label(strings::READING)
        .w(width)
        .shrink()
        .min_w(s.none)
        .h_full()
        .gap(s.md)
        .pb(s.md);
    let dock = composer.map(|c| {
        col()
            .key("composer-dock")
            .label(strings::COMPOSER)
            .w_full()
            .child(c)
    });
    column = if home {
        column
            .child(el().grow(1.0))
            .child(main)
            .children(dock)
            .child(el().grow(1.0))
    } else {
        column
            .child(
                col()
                    .key("conversation")
                    .w_full()
                    .grow(1.0)
                    .min_h(s.none)
                    .child(main),
            )
            .children(dock)
    };
    row()
        .key("reading-row")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .px(gutter)
        .child(el().grow(1.0))
        .child(column)
        .child(el().grow(1.0))
}
