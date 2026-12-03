//! The list's table head and the cell shapes the head and the rows share, so
//! a column starts at the same edge in both: a fixed cell for the selection
//! box, a share of the width for each column, a fixed cell for the menu.
//!
//! Every column title is one style, the meta line; the columns that sort end
//! in an arrow, which points the way the list runs once it is sorted by them.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography;

use crate::governance::touch_height;
use crate::scheduled::model::{RoutineSort, ScheduledList};
use crate::scheduled::strings::{ScheduledWords as W, one, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

// Why: the name takes twice the width of each other column.
pub(super) const WIDE_CELL: f32 = 2.0;
pub(super) const NARROW_CELL: f32 = 1.0;

pub(super) const UNSORTED_MARK: &str = "\u{2195}";
pub(super) const ASCENDING_MARK: &str = "\u{2191}";
pub(super) const DESCENDING_MARK: &str = "\u{2193}";

pub(super) fn cell(el: El, share: f32, t: &Tokens) -> El {
    el.grow(share)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
}

// The selection box before the columns and the menu after them sit in cells
// of one width, so the head leaves the same gap the rows do.
pub(super) fn edge(t: &Tokens, size: SizeClass, inside: Option<El>) -> El {
    let cell = row().w(touch_height(t, size)).center_y();
    match inside {
        Some(el) => cell.child(el),
        None => cell,
    }
}

fn mark(model: &ScheduledList, by: RoutineSort) -> &'static str {
    if model.order.by != by {
        UNSORTED_MARK
    } else if model.order.descending {
        DESCENDING_MARK
    } else {
        ASCENDING_MARK
    }
}

fn sorter<S: 'static>(
    t: &Tokens,
    (model, size): (&ScheduledList, SizeClass),
    (key, words, by): (&str, W, RoutineSort),
    send: Dispatch<S>,
) -> El {
    let l = model.locale;
    let column = word(l, words);
    let name = if model.order.by == by {
        let w = if model.order.descending {
            W::SortedDown
        } else {
            W::SortedUp
        };
        one(l, w, ("column", column))
    } else {
        one(l, W::SortBy, ("column", column))
    };
    row()
        .key(format!("scheduled-col-{key}"))
        .role("columnheader")
        .label(name)
        .focusable(true)
        .gap(t.layout.space.xs)
        .center_y()
        .on_press(move |s: &mut S| send(s, ScheduledIntent::SortBy(by)))
        .child(typography::meta(t, size, column).a11y_hidden())
        .child(
            typography::meta(t, size, mark(model, by))
                .key(format!("scheduled-col-{key}-mark"))
                .a11y_hidden(),
        )
}

fn plain(t: &Tokens, size: SizeClass, l: Locale, (key, words): (&str, W)) -> El {
    typography::meta(t, size, word(l, words))
        .key(format!("scheduled-col-{key}"))
        .role("columnheader")
}

pub(crate) fn head<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.locale;
    let by = |key, words, sort| sorter(t, (model, size), (key, words, sort), send);
    row()
        .key("scheduled-table-head")
        .role("row")
        .w_full()
        .px(t.layout.space.md)
        .gap(t.layout.space.sm)
        .center_y()
        .child(edge(t, size, None))
        .child(cell(
            by("name", W::ColName, RoutineSort::Name),
            WIDE_CELL,
            t,
        ))
        .child(cell(
            plain(t, size, l, ("status", W::ColStatus)),
            NARROW_CELL,
            t,
        ))
        .child(cell(
            by("next", W::ColNext, RoutineSort::NextRun),
            NARROW_CELL,
            t,
        ))
        .child(cell(
            by("last", W::ColLast, RoutineSort::LastRun),
            NARROW_CELL,
            t,
        ))
        .child(cell(
            plain(t, size, l, ("owner", W::ColOwner)),
            NARROW_CELL,
            t,
        ))
        .child(edge(t, size, None))
}
