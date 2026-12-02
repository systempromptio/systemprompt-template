//! The Scheduled list as Dynwork draws it.
//!
//! The title and New task, the tabs, search and the state and owner filters,
//! the bulk bar while rows are selected, then the table of routines, or the
//! state the read is in.

mod bindings;
mod filter;
mod menu;
mod rows;
mod states;
mod status;
mod toolbar;

pub use bindings::scheduled_list_bindings;
pub use filter::{in_tab, narrowed, owners, visible};
pub use menu::{DELETE_DIALOG_KEY, delete_dialog};
pub use rows::{ROUTINES_TABLE_KEY, last_words, next_words};
pub(crate) use states::{blocked, loading, offline};
pub use status::{RoutineStatus, routine_status, run_tone, status_chip, status_key, status_tone};
pub use toolbar::{SCHEDULED_SEARCH_KEY, SCHEDULED_TABS_KEY};

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};

use super::model::{ScheduledList, ScheduledLoad};
use super::strings::{ScheduledWords as W, word};
use super::{Dispatch, ScheduledHost};
use crate::governance::muted_line;

pub const SCHEDULED_LIST_KEY: &str = "scheduled-list";

fn table<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = model.locale;
    let shown = visible(model);
    let mut body = col()
        .key(ROUTINES_TABLE_KEY)
        .role("table")
        .label(word(l, W::Title))
        .w_full()
        .gap(t.layout.space.xxs);
    if !size.is_compact() {
        body = body.child(rows::head(t, model, size, send));
    }
    if shown.is_empty() {
        let words = if model.rows.is_empty() {
            W::Empty
        } else {
            W::NoMatch
        };
        return body.child(muted_line(t, "scheduled-empty", word(l, words), size));
    }
    let drawn: Vec<El> = shown
        .into_iter()
        .map(|r| rows::routine_row(t, r, model, (size, send), layer))
        .collect();
    body.children(drawn)
}

fn content<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let cx = (size, model.locale);
    if model.load == ScheduledLoad::Loading {
        return loading(t, "scheduled-loading", cx);
    }
    if let Some(blocked) = blocked(t, &model.load, cx, send) {
        return blocked;
    }
    table(t, model, size, send, layer)
}

pub fn scheduled_list<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    (edit, host): (&TextEdit, ScheduledHost<S>),
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let send = host.send;
    let panel = col()
        .key("scheduled-panel")
        .w_full()
        .gap(s.md)
        .children(offline(t, &model.load, (size, l)))
        .child(toolbar::filters(t, model, edit, host, size))
        .children(toolbar::bulk_bar(t, model, size, send))
        .child(content(t, model, size, send, layer));
    menu::list_delete(t, model, send, layer);
    col()
        .key(SCHEDULED_LIST_KEY)
        .role("region")
        .label(word(l, W::Title))
        .w_full()
        .px(if size.is_compact() { s.md } else { s.lg })
        .py(s.md)
        .gap(s.md)
        .child(toolbar::title_bar(t, (size, l), send))
        .child(toolbar::tabs(t, model, size, send))
        .child(panel)
}
