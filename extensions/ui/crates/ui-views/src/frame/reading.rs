//! The reading column: the centred measure the conversation is set in, with
//! the composer docked at its foot, and the gutter that keeps it off a
//! phone's edges.

use crate::frame::strings::FrameWords;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::TimelineWidth;

// Why: at Regular and Wide the column takes the person's timeline width
// (`LayoutPrefs::timeline`), centred, clamped to `room`: what the
// conversation's own column leaves inside its gutters, so a docked sidebar
// or pane narrows the measure rather than pushing it past the column. At
// Compact the column is the whole width inside the phone gutter.
pub(super) const fn measure(timeline: TimelineWidth, room: f32) -> f32 {
    timeline.column().min(room.max(0.0))
}

// Why: a phone's reading column keeps at least 16 pt from the screen's
// edges whatever spacing step the brand declares (Graphite's md is 8 pt),
// so text never runs to the material.
const PHONE_GUTTER: f32 = 16.0;

pub(super) const fn phone_gutter(t: &Tokens) -> f32 {
    t.layout.space.md.max(PHONE_GUTTER)
}

// Why: the conversation is a centred column of a reading measure, with the
// composer docked at its foot; on the home state `main` is the empty
// session (the greeting, the composer and its suggestions), centred in the
// page. `gutter` keeps the column off the surface's edges.
pub(super) fn reading(
    t: &Tokens,
    home: bool,
    (main, composer): (El, Option<El>),
    gutter: f32,
    (width, locale): (Option<f32>, Locale),
) -> El {
    let s = &t.layout.space;
    let mut column = col()
        .key("reading")
        .role("group")
        .label(FrameWords::Reading.text(locale))
        .shrink()
        .min_w(s.none)
        .h_full()
        .gap(s.md)
        .pb(s.md);
    column = match width {
        Some(w) => column.w(w),
        None => column.w_full(),
    };
    let dock = composer.map(|c| {
        col()
            .key("composer-dock")
            .label(FrameWords::Composer.text(locale))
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
    centred(t, "reading-row", column, gutter).grow(1.0)
}

// Why: the session's head sits over the reading column at the column's
// width, on the window's ground, with a hairline under it across the
// whole content area.
pub(super) fn head(t: &Tokens, head: El, gutter: f32, width: Option<f32>) -> El {
    let s = &t.layout.space;
    let slot = row()
        .key("header-column")
        .shrink()
        .min_w(s.none)
        .child(head);
    let slot = match width {
        Some(w) => slot.w(w),
        None => slot.w_full(),
    };
    centred(t, "header-band", slot, gutter)
        .py(s.sm)
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            t.kit.c.border_muted,
        )
}

// Why: under its head the conversation is cut at the hairline, so a
// scrolled reply passes under the head and never through it.
pub(super) fn headed(
    t: &Tokens,
    session_head: Option<El>,
    column: El,
    gutter: f32,
    width: Option<f32>,
) -> El {
    let s = &t.layout.space;
    match session_head {
        Some(h) => col()
            .key("session")
            .w_full()
            .h_full()
            .child(head(t, h, gutter, width))
            .child(column.min_h(s.none).clip_soft(s.none)),
        None => column,
    }
}

fn centred(t: &Tokens, key: &'static str, column: El, gutter: f32) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(t.layout.space.none)
        .px(gutter)
        .child(el().grow(1.0))
        .child(column)
        .child(el().grow(1.0))
}
