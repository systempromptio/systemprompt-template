//! A table a person works in. At Regular and Wide a cell is pressed (or
//! Enter on it) to open a field in its place: Enter saves, Tab saves and
//! opens the next cell, Escape cancels. At every size each row carries Edit
//! row, which opens the row sheet, and Remove row; Add row sits at the foot.
//! A cell's row is its source row, so an edit lands under any sort or filter.

use systemprompt_artifact_wire::Column;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{Cell, ColumnWidth, ViewColumn, ViewRow};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextEdit, Tx, row, text};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_sections::artifact::{
    Artifact, ArtifactIntent, ArtifactSay, EditOp, EditTarget, ShownRow, Value,
};

use systemprompt_ui_sections::row::RowRef;

use super::body::button;
use super::host::{ArtifactEdits, InlineHost};
use super::keys::{cell_key, input_key, remove_row_key, row_edit_key};
use super::strings::InlineWords as W;
use super::{convert, look_key};

pub(super) const ACTIONS: &str = "actions";

pub(super) struct Grid<'a> {
    pub art: &'a Artifact,
    pub base: &'a str,
    pub edits: &'a ArtifactEdits,
    pub columns: &'a [Column],
}

pub(super) fn actions_column(locale: Locale, share: f32) -> ViewColumn {
    ViewColumn::new(ACTIONS, W::Actions.text(locale), ColumnWidth::Flex(share))
}

pub(super) fn cell_slot(id: &RowRef, row: usize, column: &str) -> String {
    look_key(id, &format!("cell-{row}-{column}"))
}

// Why: `after` is the next shown row, where Tab goes from the last column.
pub(super) fn view_row<S: 'static>(
    t: &Tokens,
    at: (Locale, SizeClass),
    g: &Grid<'_>,
    (r, after): (&ShownRow, Option<&ShownRow>),
    host: InlineHost<S>,
) -> ViewRow {
    let (locale, size) = at;
    let words: Vec<String> = r.cells.iter().map(|v| convert::cell(locale, v)).collect();
    let label = words.first().cloned().unwrap_or_default();
    let mut cells: Vec<Cell> = Vec::with_capacity(g.columns.len() + 1);
    for (c, column) in g.columns.iter().enumerate() {
        let shown = words.get(c).cloned().unwrap_or_default();
        let typed = r.cells.get(c).map(convert::typed).unwrap_or_default();
        let next = g.columns.get(c + 1).map_or_else(
            || {
                after.and_then(|n| {
                    g.columns.first().map(|first| {
                        let seed = n.cells.first().map(convert::typed).unwrap_or_default();
                        (n.index, first.key.clone(), seed)
                    })
                })
            },
            |following| {
                let seed = r.cells.get(c + 1).map(convert::typed).unwrap_or_default();
                Some((r.index, following.key.clone(), seed))
            },
        );
        let el = if size == SizeClass::Compact {
            text(shown.clone())
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_base)
        } else if g.art.look.edit.open
            == Some(EditTarget::Cell {
                row: r.index,
                column: column.key.clone(),
            })
        {
            field(t, g, (r.index, &column.key, &typed), next, host)
        } else {
            pressable(t, at, g, (r.index, &column.key, &shown, &typed), host)
        };
        cells.push(Cell::element(shown, el));
    }
    cells.push(Cell::element(
        W::Actions.text(locale),
        actions(t, at, g, r, host),
    ));
    ViewRow::new(r.index.to_string(), label).cells(cells)
}

fn pressable<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    g: &Grid<'_>,
    (index, column, shown, typed): (usize, &str, &str, &str),
    host: InlineHost<S>,
) -> El {
    let slot = cell_slot(&g.art.id, index, column);
    let (id, seed, name) = (g.art.id.clone(), typed.to_owned(), column.to_owned());
    t.kit
        .interactive(
            row()
                .key(cell_key(g.base, index, column))
                .role("button")
                .label(shown.to_owned())
                .description(W::CellHint.text(locale))
                .focusable(true)
                .press_on_return()
                .w_full()
                .min_h(crate::look::hit(t, size))
                .min_w(crate::look::hit(t, size))
                .center_y(),
        )
        .on_press(move |state: &mut S| {
            *host.edit(state, &slot) = TextEdit::new(seed.clone());
            let target = EditTarget::Cell {
                row: index,
                column: name.clone(),
            };
            host.go(
                state,
                ArtifactIntent::BeginEdit {
                    id: id.clone(),
                    target,
                },
            );
        })
        .child(
            text(shown.to_owned())
                .font(TextRole::Body.style(t, size))
                .color(t.kit.c.text_base)
                .truncate()
                .a11y_hidden(),
        )
}

fn field<S: 'static>(
    t: &Tokens,
    g: &Grid<'_>,
    (index, column, typed): (usize, &str, &str),
    next: Option<(usize, String, String)>,
    host: InlineHost<S>,
) -> El {
    let key = cell_key(g.base, index, column);
    let slot = cell_slot(&g.art.id, index, column);
    let edit = g
        .edits
        .get(&slot)
        .cloned()
        .unwrap_or_else(|| TextEdit::new(typed.to_owned()));
    let label = g
        .columns
        .iter()
        .find(|c| c.key == column)
        .map_or_else(String::new, |c| c.label.clone());
    let save = Save {
        id: g.art.id.clone(),
        slot: slot.clone(),
        row: index,
        column: column.to_owned(),
    };
    let keyed = save.clone();
    TextFieldProps::new(format!("{key}-field"), label)
        .labelless()
        .autofocus()
        .input_key(input_key(&key))
        .view_with(
            t,
            &edit,
            move |state: &mut S| host.edit(state, &slot),
            move |input| {
                input
                    .on_submit(move |state: &mut S, _| save.send(state, host))
                    .on_key(
                        move |state: &mut S, ev: &KeyEvent, _: &mut Tx| match ev.key {
                            Key::Escape => {
                                host.go(state, ArtifactIntent::CancelEdit(keyed.id.clone()));
                                true
                            },
                            Key::Tab => {
                                keyed.send(state, host);
                                if let Some((row, column, seed)) = &next {
                                    *host.edit(state, &cell_slot(&keyed.id, *row, column)) =
                                        TextEdit::new(seed.clone());
                                    let target = EditTarget::Cell {
                                        row: *row,
                                        column: column.clone(),
                                    };
                                    let id = keyed.id.clone();
                                    host.go(state, ArtifactIntent::BeginEdit { id, target });
                                }
                                true
                            },
                            _ => false,
                        },
                    )
            },
        )
}

#[derive(Clone)]
struct Save {
    id: RowRef,
    slot: String,
    row: usize,
    column: String,
}

impl Save {
    fn send<S>(&self, state: &mut S, host: InlineHost<S>) {
        let value = Value::Text(host.text(state, &self.slot));
        let op = EditOp::SetCell {
            row: self.row,
            column: self.column.clone(),
            value,
        };
        host.go(
            state,
            ArtifactIntent::Edit {
                id: self.id.clone(),
                op,
            },
        );
    }
}

fn actions<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    g: &Grid<'_>,
    r: &ShownRow,
    host: InlineHost<S>,
) -> El {
    let index = r.index;
    let seeds: Vec<(String, String)> = g
        .columns
        .iter()
        .zip(&r.cells)
        .map(|(c, v)| {
            (
                super::row_sheet::slot(&g.art.id, index, &c.key),
                convert::typed(v),
            )
        })
        .collect();
    let id = g.art.id.clone();
    let edit = button(
        t,
        size,
        (
            row_edit_key(g.base, index),
            ArtifactSay::EditRow.text(locale),
        ),
        true,
        move |state: &mut S| {
            for (slot, seed) in &seeds {
                *host.edit(state, slot) = TextEdit::new(seed.clone());
            }
            let target = EditTarget::Row { row: index };
            host.go(
                state,
                ArtifactIntent::BeginEdit {
                    id: id.clone(),
                    target,
                },
            );
        },
    );
    let id = g.art.id.clone();
    let remove = button(
        t,
        size,
        (
            remove_row_key(g.base, index),
            ArtifactSay::RemoveRow.text(locale),
        ),
        true,
        move |state: &mut S| {
            let op = EditOp::RemoveRow { row: index };
            host.go(state, ArtifactIntent::Edit { id: id.clone(), op });
        },
    );
    row()
        .gap(t.layout.space.xxs)
        .center_y()
        .child(edit)
        .child(remove)
}
