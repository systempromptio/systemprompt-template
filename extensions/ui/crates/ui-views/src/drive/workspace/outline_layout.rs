//! How the open document lays out the room it is given: the index beside
//! the page is as wide as the person last dragged it (within a short
//! heading's and a long one's width, in body-text ems), and the bar steps
//! down by its width, wide to narrow, so no part of it wraps or overlaps:
//! faces first, then the format chip.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Key, KeyEvent, Phase, el};
use systemprompt_ui_components::{layout, pointer};

use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{Report, WorkspaceReport};

const DIVIDER_KEY: &str = "workspace-outline-divider";

// Why: the index's default, least and greatest width, in body-text ems: a
// short heading fits at the least, a long one at the greatest.
const DEFAULT_EMS: f32 = 15.0;
const LEAST_EMS: f32 = 12.0;
const GREATEST_EMS: f32 = 30.0;

// Why: the bar's boundaries in body-text ems, the widths at which each
// step's parts were measured to fit with the longest language's labels.
const WIDE_EMS: f32 = 76.0;
const MEDIUM_EMS: f32 = 67.0;
const COMPACT_EMS: f32 = 48.0;

// Why: how the bar spends its width, widest first. Wide holds three faces
// and the format chip; Medium two faces; Compact one; Narrow drops the chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BarStep {
    Narrow,
    Compact,
    Medium,
    Wide,
}

impl BarStep {
    #[must_use]
    pub const fn badge(self) -> bool {
        !matches!(self, Self::Narrow)
    }

    #[must_use]
    pub const fn faces(self) -> usize {
        match self {
            Self::Wide => 3,
            Self::Medium => 2,
            Self::Compact | Self::Narrow => 1,
        }
    }
}

// Why: the step of a bar this wide (points); the wider a window, the more
// the bar keeps.
#[must_use]
pub fn bar_step(t: &Tokens, width: f32) -> BarStep {
    let em = t.kit.ty.ui.size;
    if width >= em * WIDE_EMS {
        BarStep::Wide
    } else if width >= em * MEDIUM_EMS {
        BarStep::Medium
    } else if width >= em * COMPACT_EMS {
        BarStep::Compact
    } else {
        BarStep::Narrow
    }
}

// Why: the index's least, greatest and default width in points.
#[must_use]
pub fn outline_range(t: &Tokens) -> (f32, f32, f32) {
    let em = t.kit.ty.ui.size;
    (em * LEAST_EMS, em * GREATEST_EMS, em * DEFAULT_EMS)
}

// Why: a width kept from another screen or an older layout is drawn within
// the bounds, and none kept is the default.
#[must_use]
pub fn outline_width(t: &Tokens, kept: Option<u32>) -> f32 {
    let (least, greatest, default) = outline_range(t);
    kept.map_or(default, |px| (px as f32).clamp(least, greatest))
}

// Why: the strip between the index and the page: a drag, the arrow keys
// (Shift for a larger step), a reader's increment and Home (the default)
// resize it; every change is a report with the width in whole points, and
// the drag's end or a key's step settles it so the host keeps it once.
pub(super) fn divider<S: 'static>(t: &Tokens, doc: &WorkspaceDocument, send: Report<S>) -> El {
    let s = &t.layout.space;
    let (least, greatest, default) = outline_range(t);
    let width = outline_width(t, doc.panes.outline_width);
    let (fine, coarse) = (s.xs, s.xl);
    let to =
        move |px: f32| WorkspaceReport::ResizeOutline(px.clamp(least, greatest).round() as u32);
    let line = layout::hairline_frame(t, el().w(s.none).h_full()).a11y_hidden();
    el().key(DIVIDER_KEY)
        .role("separator")
        .label(W::ResizeOutline.text(doc.locale))
        .range_value(f64::from(width), f64::from(least), f64::from(greatest))
        .range_step(f64::from(fine))
        .w(s.xs)
        .h_full()
        .center_y()
        .justify_end()
        .cursor(pointer::RESIZE_COLUMN)
        .focusable(true)
        .focus_fill(t.colors.selection)
        .hover(t.colors.selection)
        .child(line)
        .on_drag(move |st: &mut S, d: &mut Drag, _| {
            if d.phase == Phase::Down {
                d.data = width;
            }
            let at = if d.cancelled() { d.data } else { d.data + d.dx };
            send(st, to(at));
            if d.phase == Phase::Up {
                send(st, WorkspaceReport::SettleOutline);
            }
        })
        .on_key(move |st: &mut S, ev: &KeyEvent, _| {
            let step = if ev.mods.shift { coarse } else { fine };
            let at = match ev.key {
                Key::Left => width - step,
                Key::Right => width + step,
                Key::Home => default,
                _ => return false,
            };
            send(st, to(at));
            send(st, WorkspaceReport::SettleOutline);
            true
        })
        .on_set_value(move |st: &mut S, value, _| {
            send(st, to(value as f32));
            send(st, WorkspaceReport::SettleOutline);
        })
}
