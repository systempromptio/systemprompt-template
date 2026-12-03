//! The header row of a [`TableView`](super::TableView): the selection
//! column's select-all checkbox, then one title per shown column; a sortable
//! title is a button that shows its direction and hands its key to the sort
//! intent.

use super::column::{SortDirection, ViewColumn};
use super::grid::{Pick, Whole, selection_width, sized};
use super::strings::TableWords;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, icon, row, text};
use crate::theme::rune_kit::Checkbox;
use crate::typography::TextRole;

pub(super) fn head<S: 'static>(
    t: &Tokens,
    (key, class, locale): (&str, SizeClass, Locale),
    columns: &[(usize, &ViewColumn)],
    (selecting, select_all, (all, some)): (bool, Option<Whole<S>>, (bool, bool)),
    sort: Option<&Pick<S>>,
) -> El {
    let c = &t.kit.c;
    let mut line = row()
        .key(format!("{key}-header"))
        .role("row")
        .row_index(0)
        .w_full()
        .min_h(class.row_height(t))
        .sticky_top(t.layout.space.none)
        .fill(c.layer_02)
        .border_sides([0.0, 0.0, t.layout.hairline, 0.0], c.border_muted);
    if selecting {
        let mut slot = sized(
            t,
            format!("{key}-head-select"),
            selection_width(t, class),
            false,
        )
        .role("columnheader")
        .column_index(0);
        if let Some(f) = select_all {
            let check = Checkbox::new(all)
                .indeterminate(some && !all)
                .on_toggle(move |s: &mut S| f(s))
                .build(&t.kit)
                .label(TableWords::SelectAll.text(locale))
                .key(format!("{key}-select-all"))
                .min_h(class.hit_target(t))
                .min_w(class.hit_target(t));
            slot = slot.child(crate::focus::ring(t, check));
        }
        line = line.child(slot);
    }
    let offset = usize::from(selecting);
    for (at, (i, column)) in columns.iter().enumerate() {
        line = line.child(title(
            t,
            (key, locale),
            (*i, at + offset),
            column,
            sort.cloned(),
        ));
    }
    line
}

fn title<S: 'static>(
    t: &Tokens,
    (key, locale): (&str, Locale),
    (i, at): (usize, usize),
    column: &ViewColumn,
    sort: Option<Pick<S>>,
) -> El {
    let c = &t.kit.c;
    let name = match column.sorted {
        Some(SortDirection::Ascending) => {
            format!("{}, {}", column.label, TableWords::Ascending.text(locale))
        },
        Some(SortDirection::Descending) => {
            format!("{}, {}", column.label, TableWords::Descending.text(locale))
        },
        None => column.label.clone(),
    };
    let ink = if column.sorted.is_some() {
        c.text_base
    } else {
        c.text_muted
    };
    let mut cell = sized(t, format!("{key}-head-{i}"), column.width, column.numeric)
        .role("columnheader")
        .label(name)
        .column_index(at)
        .child(
            text(column.label.clone())
                .font(TextRole::Meta.style(t, SizeClass::Regular))
                .color(ink)
                .truncate()
                .a11y_hidden(),
        );
    if let Some(direction) = column.sorted {
        let glyph = match direction {
            SortDirection::Ascending => t.kit.glyph.chevron_up,
            SortDirection::Descending => t.kit.glyph.chevron_down,
        };
        cell = cell.child(
            icon(glyph, t.icons.sm)
                .key(format!("{key}-head-{i}-sort"))
                .color(ink)
                .a11y_hidden(),
        );
    }
    match sort {
        Some(f) if column.sortable => {
            let id = column.key.clone();
            let cell = t
                .kit
                .interactive(cell.focusable(true))
                .on_press(move |s: &mut S| f(s, &id));
            crate::focus::ring(t, cell)
        },
        _ => cell,
    }
}
