//! A data table for an artifact the agent made: a header row, then one row per
//! record, inside a horizontal scroll viewport when the columns are wider than
//! the pane.
//!
//! The header sticks to the top of the nearest vertical scroll viewport around
//! the table (Rune's sticky top skips the horizontal one), so it stays in view
//! while a long table scrolls under it. Figures are end aligned in tabular
//! digits, rows alternate between the surface and the first layer, a row
//! under the pointer takes the hover overlay, the selected row the accent
//! tinted selection ground, the header is set small in the medium weight and
//! the secondary ink over a one point rule, a caption
//! under the table counts the rows, and a table with no rows says so in one
//! line under its header. Rune-kit's `Table` is not used: it reads its rows
//! from the caller's state through accessors and needs a bounded viewport to
//! virtualise, and an artifact's rows are a short, owned list drawn in the
//! pane's own scroll.

use crate::empty_state::EmptyState;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row, text};
use crate::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use crate::typography::TextRole;

mod column;
mod figures;
mod grid;
mod head;
mod press;
mod row;
mod strings;
#[cfg(test)]
mod tests;

pub use column::{Cell, ColumnPriority, ColumnWidth, SortDirection, ViewColumn, ViewRow};
use figures::width;
use press::{RowPress, pressable};
pub use figures::{figure, tabular};
pub use grid::TableView;

/// One column of a [`DataTable`]: its key, its heading and whether its
/// values are figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub numeric: bool,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, label: impl Into<String>, numeric: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            numeric,
        }
    }
}

/// A read-only data table. Cells are the caller's display text, row by row
/// in column order; a short row leaves its last cells blank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataTable {
    key: String,
    label: String,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<String>>,
    caption: Option<String>,
    empty: String,
    selected: Option<usize>,
    press: Option<RowPress>,
}

impl DataTable {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            caption: None,
            empty: String::new(),
            selected: None,
            press: None,
        }
    }

    #[must_use]
    pub fn columns(mut self, columns: Vec<TableColumn>) -> Self {
        self.columns = columns;
        self
    }

    #[must_use]
    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }

    // Why: the muted line under the table, the row count in the caller's words.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    // Why: the record the details pane shows, drawn on the selection ground.
    #[must_use]
    pub const fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    // Why: rows act when pressed: each is a tab stop the arrows rove between,
    // Enter and Space press it, and `f` hears the row's index; without it the
    // rows stay inert.
    #[must_use]
    pub fn on_row_press<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.press = Some(RowPress::new(f));
        self
    }

    // Why: the one line a table with no rows shows under its header.
    #[must_use]
    pub fn empty(mut self, line: impl Into<String>) -> Self {
        self.empty = line.into();
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let widths: Vec<f32> = (0..self.columns.len())
            .map(|c| width(t, &self.columns[c], &self.rows, c))
            .collect();
        let mut grid = col().key(format!("{}-grid", self.key));
        if self.press.is_some() {
            grid = grid.focus_group();
        }
        grid = grid.child(header(
            t,
            &self.key,
            &self.columns,
            &widths,
        ));
        for (r, cells) in self.rows.iter().enumerate() {
            let line = body_row(t, &self.key, (r, cells), &self.columns, &widths);
            let line = mark(t, line, r, self.selected == Some(r));
            grid = grid.child(match &self.press {
                Some(press) => pressable(t, line, press, r, format!("{}-row-{r}", self.key)),
                None => line,
            });
        }
        let scroll = col()
            .key(format!("{}-scroll", self.key))
            .w_full()
            .scroll_x()
            .child(grid)
            .scroll_bar_styled(ScrollBarStyle::native(
                t.colors.scrollbar_thumb,
                t.colors.scrollbar_thumb_hover,
            ));
        let mut root = col()
            .key(self.key.clone())
            .role("table")
            .label(self.label)
            .row_count(self.rows.len() + 1)
            .column_count(self.columns.len())
            .w_full()
            .gap(s.xs)
            .child(scroll);
        if self.rows.is_empty() {
            root = root.child(EmptyState::new(format!("{}-empty", self.key), self.empty).build(t));
        }
        if let Some(caption) = self.caption {
            root = root.child(
                text(caption.clone())
                    .key(format!("{}-caption", self.key))
                    .role("text")
                    .label(caption)
                    .font(TextRole::Meta.style(t, SizeClass::Regular))
                    .color(TextRole::Meta.ink(t))
                    .px(s.sm),
            );
        }
        root
    }
}

// Why: the header holds to the pane's top while the rows scroll under it,
// on the opaque ground so they do not show through, ruled off with the
// hairline; its words are the small medium step in the secondary ink, a
// label for the columns rather than a row of data.
fn header(t: &Tokens, key: &str, columns: &[TableColumn], widths: &[f32]) -> El {
    let c = &t.kit.c;
    let none = t.layout.space.none;
    let mut head = row()
        .key(format!("{key}-header"))
        .role("row")
        .row_index(0)
        .sticky_top(t.layout.space.none)
        .fill(c.page)
        .border_sides([none, none, t.layout.edge, none], c.border_base);
    for (i, column) in columns.iter().enumerate() {
        let style = t.kit.ty.small_medium;
        let words = text(column.label.clone())
            .font(if column.numeric {
                tabular(style)
            } else {
                style
            })
            .color(c.text_muted)
            .truncate()
            .a11y_hidden();
        head = head.child(
            cell(t, format!("{key}-head-{i}"), widths[i], column.numeric)
                .role("columnheader")
                .label(column.label.clone())
                .column_index(i)
                .child(words),
        );
    }
    head
}

fn body_row(
    t: &Tokens,
    key: &str,
    (r, cells): (usize, &[String]),
    columns: &[TableColumn],
    widths: &[f32],
) -> El {
    let c = &t.kit.c;
    let none = t.layout.space.none;
    let mut line = row()
        .key(format!("{key}-row-{r}"))
        .role("row")
        .row_index(r + 1)
        .border_sides([none, none, t.layout.edge, none], c.border_muted);
    for (i, column) in columns.iter().enumerate() {
        let value = cells.get(i).cloned().unwrap_or_default();
        let style = TextRole::Body.style(t, SizeClass::Regular);
        let words = text(value.clone())
            .key(format!("{key}-text-{r}-{i}"))
            .font(if column.numeric {
                tabular(style)
            } else {
                style
            })
            .color(c.text_base)
            .truncate()
            .a11y_hidden();
        line = line.child(
            cell(t, format!("{key}-cell-{r}-{i}"), widths[i], column.numeric)
                .role("cell")
                .label(value)
                .column_index(i)
                .child(words),
        );
    }
    line
}

// Why: a row's ground: the selection ground when selected, else the
// alternating surface, with the hover overlay over either.
fn mark(t: &Tokens, line: El, r: usize, selected: bool) -> El {
    let c = &t.kit.c;
    let line = if selected {
        line.fill(t.colors.interaction_selected)
            .focus_selected(true)
    } else if r % 2 == 1 {
        line.fill(c.layer_01)
    } else {
        line
    };
    line.hover(c.hover)
}

// Why: one box per cell at its column's width, so header and rows line up;
// a figure column puts its text at the trailing edge.
fn cell(t: &Tokens, key: String, width: f32, numeric: bool) -> El {
    let s = &t.layout.space;
    let el = col()
        .key(key)
        .w(width)
        .min_h(t.density.desktop.row)
        .px(s.sm)
        .py(s.xxs)
        .justify_center();
    if numeric { el.items_end() } else { el }
}
