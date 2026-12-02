//! The list's table: a head whose name, next-run and last-run columns sort,
//! and one row per routine with its selection box, name, status chip, next
//! and last run in the locale's relative time, owner and menu. At Compact
//! the columns fold into one line under the name.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::menu::row_menu;
use super::status::{routine_status, status_chip, status_key};
use crate::governance::{touch_height, two_line_height};
use crate::scheduled::model::{RoutineRow, RoutineSort, ScheduledList};
use crate::scheduled::strings::{ScheduledWords as W, one, run_line, until, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

pub const ROUTINES_TABLE_KEY: &str = "scheduled-table";

// Why: the name takes twice the width of each other column.
const WIDE_CELL: f32 = 2.0;
const NARROW_CELL: f32 = 1.0;

type Cx = (SizeClass, Locale);

fn cell(el: El, share: f32, t: &Tokens) -> El {
    el.grow(share)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
}

fn sorter<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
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
    ButtonProps::new(format!("scheduled-col-{key}"), column)
        .kind(ButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, ScheduledIntent::SortBy(by)))
        .label(name)
        .role("columnheader")
}

pub(crate) fn head<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let l = model.locale;
    let plain = |key: &str, words: W| {
        typography::meta(t, size, word(l, words))
            .key(format!("scheduled-col-{key}"))
            .role("columnheader")
    };
    row()
        .key("scheduled-table-head")
        .role("row")
        .w_full()
        .px(t.layout.space.md)
        .gap(t.layout.space.sm)
        .center_y()
        .child(cell(
            sorter(t, model, ("name", W::ColName, RoutineSort::Name), send),
            WIDE_CELL,
            t,
        ))
        .child(cell(plain("status", W::ColStatus), NARROW_CELL, t))
        .child(cell(
            sorter(t, model, ("next", W::ColNext, RoutineSort::NextRun), send),
            NARROW_CELL,
            t,
        ))
        .child(cell(
            sorter(t, model, ("last", W::ColLast, RoutineSort::LastRun), send),
            NARROW_CELL,
            t,
        ))
        .child(cell(plain("owner", W::ColOwner), NARROW_CELL, t))
}

#[must_use]
pub fn next_words(r: &RoutineRow, l: Locale) -> String {
    r.next
        .map_or_else(|| word(l, W::NotScheduled).to_owned(), |n| until(l, n))
}

#[must_use]
pub fn last_words(r: &RoutineRow, l: Locale) -> String {
    r.last.map_or_else(
        || word(l, W::NeverRan).to_owned(),
        |x| run_line(l, x.state, x.ago),
    )
}

fn spoken(r: &RoutineRow, l: Locale) -> String {
    let status = word(l, status_key(routine_status(r)));
    let unread = if r.unread {
        format!(", {}", word(l, W::Unread))
    } else {
        String::new()
    };
    format!(
        "{}, {status}, {}: {}, {}: {}, {}{unread}",
        r.name,
        word(l, W::ColNext),
        next_words(r, l),
        word(l, W::ColLast),
        last_words(r, l),
        r.owner
    )
}

fn columns(t: &Tokens, r: &RoutineRow, key: &str, (size, l): Cx) -> Vec<El> {
    let meta = |part: &str, words: String, share: f32| {
        cell(
            typography::meta(t, size, words)
                .key(format!("{key}-{part}"))
                .a11y_hidden(),
            share,
            t,
        )
    };
    vec![
        cell(
            status_chip(t, format!("{key}-status"), r, (size, l)).a11y_hidden(),
            NARROW_CELL,
            t,
        ),
        meta("next", next_words(r, l), NARROW_CELL),
        meta("last", last_words(r, l), NARROW_CELL),
        meta("owner", r.owner.clone(), NARROW_CELL),
    ]
}

pub(crate) fn routine_row<S: 'static>(
    t: &Tokens,
    r: &RoutineRow,
    model: &ScheduledList,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = model.locale;
    let key = format!("routine-{}", r.id.as_str());
    let picked = model.selected.contains(&r.id);
    let (pick_id, open_id) = (r.id.clone(), r.id.clone());
    let select = CheckboxProps::new(
        format!("{key}-select"),
        one(l, W::Select, ("name", &r.name)),
        picked,
    )
    .view(t, move |s: &mut S| {
        send(s, ScheduledIntent::ToggleSelect(pick_id.clone()));
    })
    .min_h(touch_height(t, size));
    let open = model.menu.as_ref() == Some(&r.id);
    let menu = row_menu(t, r, (open, size, l), send, layer);
    let name = typography::body_strong(t, size, r.name.clone())
        .key(format!("{key}-name"))
        .a11y_hidden();
    let base = row()
        .key(key.clone())
        .role("row")
        .label(spoken(r, l))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(t.layout.space.md)
        .gap(t.layout.space.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(t.kit.c.hover)
        .on_press(move |s: &mut S| send(s, ScheduledIntent::Open(open_id.clone())))
        .child(select);
    if size.is_compact() {
        let line = format!("{} · {}", next_words(r, l), last_words(r, l));
        let stack = col()
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .gap(t.layout.space.xxs)
            .child(
                row()
                    .gap(t.layout.space.xs)
                    .center_y()
                    .child(name.shrink().truncate())
                    .child(status_chip(t, format!("{key}-status"), r, (size, l)).a11y_hidden()),
            )
            .child(
                typography::meta(t, size, line)
                    .key(format!("{key}-when"))
                    .a11y_hidden()
                    .truncate(),
            );
        return base.child(stack).child(menu);
    }
    base.child(cell(name, WIDE_CELL, t))
        .children(columns(t, r, &key, (size, l)))
        .child(menu)
}
