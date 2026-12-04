//! The list's rows: one row per routine with its selection box, name, status
//! chip, next and last run in the locale's relative time, owner and menu. At
//! Compact the columns fold into one line under the name.

use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::head::{NARROW_CELL, WIDE_CELL, cell, edge};
use super::menu::row_menu;
use super::routine_status;
use super::status::{status_chip, status_key};
use crate::governance::{touch_height, two_line_height};
use crate::scheduled::model::{PageChrome, RoutineRow, ScheduledList};
use crate::scheduled::strings::{ScheduledWords as W, one, run_line, since, until, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

pub const ROUTINES_TABLE_KEY: &str = "scheduled-table";

type Cx = (SizeClass, Locale);

#[must_use]
pub fn next_words(r: &RoutineRow, l: Locale) -> String {
    r.next
        .map_or_else(|| word(l, W::NotScheduled).to_owned(), |n| until(l, n))
}

// Why: how the last run went and when; fires that failed one after another
// are counted from the second, the first being what the state says.
#[must_use]
pub fn last_words(r: &RoutineRow, l: Locale) -> String {
    let last = r.last.map_or_else(
        || word(l, W::NeverRan).to_owned(),
        |x| match x.state {
            Some(state) => run_line(l, state, x.ago),
            None => since(l, x.ago),
        },
    );
    if r.failures < 2 {
        return last;
    }
    let failed = one(l, W::FailedInARow, ("count", &r.failures.to_string()));
    format!("{last} · {failed}")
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
    .label_hidden(true)
    .view(t, move |s: &mut S| {
        send(s, ScheduledIntent::ToggleSelect(pick_id.clone()));
    })
    .min_h(touch_height(t, size));
    let select = if size.is_compact() {
        select.min_w(size.hit_target(t))
    } else {
        select
    };
    // Why: a host that presents a row's menu itself (a phone's sheet) is
    // handed the commands; the popover stays shut under it.
    let open = model.menu.as_ref() == Some(&r.id) && model.chrome == PageChrome::InPage;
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
        .min_h(if size.is_compact() {
            two_line_height(t, size)
        } else {
            size.row_height(t)
        })
        .px(t.layout.space.md)
        .gap(t.layout.space.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(t.kit.c.hover)
        .on_press(move |s: &mut S| send(s, ScheduledIntent::Open(open_id.clone())))
        .child(edge(t, size, Some(select)));
    if size.is_compact() {
        // Why: the next and the last run each take a line of their own,
        // named and wrapping, so neither is cut at a phone's width.
        let when = |part: &str, label: W, words: String| {
            typography::meta(t, size, format!("{}: {words}", word(l, label)))
                .key(format!("{key}-{part}"))
                .a11y_hidden()
                .wrap()
                .shrink()
                .min_w(t.layout.space.none)
        };
        let stack = col()
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .gap(t.layout.space.xxs)
            .py(t.layout.space.xs)
            .child(name.truncate())
            .child(status_chip(t, format!("{key}-status"), r, (size, l)).a11y_hidden())
            .child(when("next", W::ColNext, next_words(r, l)))
            .child(when("last", W::ColLast, last_words(r, l)));
        return base.child(stack).child(edge(t, size, Some(menu)));
    }
    base.child(cell(name, WIDE_CELL, t))
        .children(columns(t, r, &key, (size, l)))
        .child(edge(t, size, Some(menu)))
}
