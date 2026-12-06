//! The Scheduled list as Dynwork draws it.
//!
//! The title and New task, the tabs, search and the state and owner filter
//! chips (none while there are no tasks), the bulk bar while rows are
//! selected, then the table of routines, or the state the read is in.

mod bindings;
mod chat;
mod head;
mod links;
mod menu;
mod rows;
mod shell_title;
mod states;
mod status;
mod toolbar;

pub use bindings::scheduled_list_bindings;
pub use chat::SCHEDULED_NEW_CHAT_KEY;
pub use links::{PageLink, page_links};
pub use menu::{DELETE_DIALOG_KEY, RowCommand, delete_dialog, row_commands, row_menu_label};
pub use rows::{ROUTINES_TABLE_KEY, last_words, next_words};
pub(crate) use states::{blocked, empty, loading, offline};
pub use status::{run_tone, status_chip, status_key, status_tone};
pub use systemprompt_ui_sections::scheduled::list::{
    RoutineStatus, in_tab, narrowed, owners, routine_status, visible,
};
pub use toolbar::{SCHEDULED_SEARCH_KEY, SCHEDULED_TABS_KEY};

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, el, row};

use super::model::{ScheduledList, ScheduledLoad};
use super::strings::{ScheduledWords as W, word, word_at};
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
    if model.rows.is_empty() {
        return empty(t, (size, l), send);
    }
    if shown.is_empty() {
        return muted_line(t, "scheduled-empty", word_at(l, size, W::NoMatch), size);
    }
    let mut body = col()
        .key(ROUTINES_TABLE_KEY)
        .role("table")
        .label(word(l, W::Title))
        .w_full()
        .gap(t.layout.space.xxs);
    if !size.is_compact() {
        body = body.child(head::head(t, model, size, send));
    }
    let mut drawn: Vec<El> = Vec::new();
    for (i, r) in shown.into_iter().enumerate() {
        if size.is_compact() && i > 0 {
            drawn.push(
                row()
                    .key(format!("scheduled-rule-{i}"))
                    .w_full()
                    .a11y_hidden()
                    .child(
                        el().h(t.layout.hairline)
                            .grow(1.0)
                            .fill(t.phone.row_divider),
                    ),
            );
        }
        drawn.push(rows::routine_row(t, r, model, (size, send), layer));
    }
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

pub fn scheduled_list_under<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    (edit, host): (&TextEdit, ScheduledHost<S>),
    size: SizeClass,
    (layer, under_title): (&mut Vec<El>, Vec<El>),
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let send = host.send;
    let panel = col()
        .key("scheduled-panel")
        .w_full()
        .gap(s.md)
        .children(offline(t, &model.load, (size, l)))
        .children((!model.rows.is_empty()).then(|| toolbar::filters(t, model, edit, host, size)))
        .children(toolbar::bulk_bar(t, model, size, send))
        .child(content(t, model, size, send, layer));
    menu::list_delete(t, model, size, send, layer);
    col()
        .key(SCHEDULED_LIST_KEY)
        .role("region")
        .label(word(l, W::Title))
        .w_full()
        .px(if size.is_compact() { s.md } else { s.lg })
        .py(s.md)
        .gap(s.md)
        .children(toolbar::title_bar(t, (size, l), model.chrome, send))
        .children(under_title)
        .child(toolbar::tabs(t, model, size, send))
        .child(panel)
}
