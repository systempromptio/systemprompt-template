//! One body row of a [`TableView`](super::TableView): a checkbox in the
//! selection column, then its cells; the theme's selection fill when
//! selected, the kit's hover overlay under the pointer, a hairline under it,
//! and a tab stop of its own.

use super::column::{Cell, ViewColumn, ViewRow};
use super::grid::{Pick, selection_width, sized};
use super::strings::TableWords;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Key, KeyEvent, Tx, row, text};
use crate::theme::rune_kit::Checkbox;
use crate::typography::TextRole;

pub(super) struct RowCx<'a, S> {
    pub(super) t: &'a Tokens,
    pub(super) key: &'a str,
    pub(super) columns: &'a [(usize, &'a ViewColumn)],
    pub(super) class: SizeClass,
    pub(super) locale: Locale,
    pub(super) select: Option<Pick<S>>,
    pub(super) activate: Option<Pick<S>>,
}

pub(super) struct Nav {
    pub(super) up: Option<String>,
    pub(super) down: Option<String>,
    pub(super) page_up: Option<String>,
    pub(super) page_down: Option<String>,
}

pub(super) fn body<S: 'static>(cx: &RowCx<'_, S>, index: usize, record: ViewRow, nav: Nav) -> El {
    let t = cx.t;
    let key = cx.key;
    let c = &t.kit.c;
    let id = record.id.clone();
    let mut line = row()
        .key(format!("{key}-row-{id}"))
        .role("row")
        .label(record.label.clone())
        .row_index(index + 1)
        .w_full()
        .min_h(cx.class.row_height(t))
        .focus_selected(record.selected)
        .border_sides([0.0, 0.0, t.layout.hairline, 0.0], c.border_muted);
    if record.selected {
        line = line.fill(t.colors.interaction_selected);
    }
    if let Some(f) = cx.select.clone() {
        let pick = id.clone();
        let check = Checkbox::new(record.selected)
            .on_toggle(move |s: &mut S| f(s, &pick))
            .build(&t.kit)
            .label(format!(
                "{} {}",
                TableWords::Select.text(cx.locale),
                record.label
            ))
            .key(format!("{key}-select-{id}"))
            .min_h(cx.class.hit_target(t))
            .min_w(cx.class.hit_target(t));
        line = line.child(
            sized(
                t,
                format!("{key}-pick-{id}"),
                selection_width(t, cx.class),
                false,
            )
            .role("cell")
            .column_index(0)
            .child(crate::focus::ring(t, check)),
        );
    }
    let offset = usize::from(cx.select.is_some());
    let mut cells: Vec<Option<Cell>> = record.cells.into_iter().map(Some).collect();
    for (at, (i, column)) in cx.columns.iter().enumerate() {
        let content = cells.get_mut(*i).and_then(Option::take);
        line = line.child(cell(t, (key, &id, *i, at + offset), column, content));
    }
    let line = t.kit.interactive(line.focusable(true)).focus_ring(
        crate::focus::width(t),
        t.layout.space.none,
        crate::focus::color(t),
    );
    let own = format!("{key}-row-{id}");
    let row_key = |id: String| format!("{key}-row-{id}");
    let nav = Nav {
        up: nav.up.map(row_key),
        down: nav.down.map(row_key),
        page_up: nav.page_up.map(row_key),
        page_down: nav.page_down.map(row_key),
    };
    intents(
        line,
        (id, own),
        nav,
        (cx.select.clone(), cx.activate.clone()),
    )
}

// Why: a press selects and a double press opens; with the row itself
// focused, Return opens without selecting, Space falls through to the press,
// the arrows move focus to the row above or below, and Page Up and Page
// Down a page of rows at a time.
fn intents<S: 'static>(
    line: El,
    (id, own): (String, String),
    nav: Nav,
    (select, activate): (Option<Pick<S>>, Option<Pick<S>>),
) -> El {
    let line = match select {
        Some(f) => {
            let pick = id.clone();
            line.on_press(move |s: &mut S| f(s, &pick))
        },
        None => line,
    };
    let line = match activate.clone() {
        Some(f) => {
            let open = id.clone();
            line.on_double_press(move |s: &mut S| f(s, &open))
        },
        None => line,
    };
    line.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
        if tx.focused() != Some(own.as_str()) {
            return false;
        }
        let to = match ev.key {
            Key::Enter => {
                return activate.as_ref().is_some_and(|f| {
                    f(s, &id);
                    true
                });
            },
            Key::Up => nav.up.clone(),
            Key::Down => nav.down.clone(),
            Key::PageUp => nav.page_up.clone(),
            Key::PageDown => nav.page_down.clone(),
            _ => return false,
        };
        if let Some(k) = to {
            tx.scroll_into_view(k.clone());
            tx.focus(k, true);
        }
        true
    })
}

fn cell(
    t: &Tokens,
    (key, id, i, at): (&str, &str, usize, usize),
    column: &ViewColumn,
    content: Option<Cell>,
) -> El {
    let slot = sized(
        t,
        format!("{key}-cell-{id}-{i}"),
        column.width,
        column.numeric,
    )
    .role("cell")
    .column_index(at);
    match content {
        Some(Cell::Element { label, body }) => slot.label(label).child(body),
        Some(Cell::Text(value)) => {
            let style = TextRole::Body.style(t, SizeClass::Regular);
            let words = text(value.clone())
                .key(format!("{key}-text-{id}-{i}"))
                .font(if column.numeric {
                    super::tabular(style)
                } else {
                    style
                })
                .color(t.kit.c.text_base)
                .truncate()
                .a11y_hidden();
            slot.label(value).child(words)
        },
        None => slot,
    }
}
