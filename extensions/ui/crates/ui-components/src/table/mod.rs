//! A data table for an artifact the agent made: a header row, then one row per
//! record, inside a horizontal scroll viewport when the columns are wider than
//! the pane.
//!
//! The header sticks to the top of the nearest vertical scroll viewport around
//! the table (Rune's sticky top skips the horizontal one), so it stays in view
//! while a long table scrolls under it. Figures are end aligned in tabular
//! digits, rows alternate between the surface and the first layer, a caption
//! under the table counts the rows, and a table with no rows says so in one
//! line under its header. Rune-kit's `Table` is not used: it reads its rows
//! from the caller's state through accessors and needs a bounded viewport to
//! virtualise, and an artifact's rows are a short, owned list drawn in the
//! pane's own scroll.

use crate::empty_state::EmptyState;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle, col, row, text};
use crate::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use crate::typography::TextRole;

// Why: OpenType tabular figures, so a column of figures lines up digit by
// digit.
const TABULAR: &str = "'tnum' 1";

// Why: a column's width is estimated from its longest text at about this
// share of the type size per character, then held between the two bounds
// so one long value neither squeezes nor stretches the table.
const ADVANCE: f32 = 0.6;
const COLUMN_MIN: f32 = 72.0;
const COLUMN_MAX: f32 = 320.0;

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
        let mut grid = col().key(format!("{}-grid", self.key)).child(header(
            t,
            &self.key,
            &self.columns,
            &widths,
        ));
        for (r, cells) in self.rows.iter().enumerate() {
            grid = grid.child(body_row(t, &self.key, (r, cells), &self.columns, &widths));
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
// on a fill so they do not show through, ruled off with the hairline.
fn header(t: &Tokens, key: &str, columns: &[TableColumn], widths: &[f32]) -> El {
    let c = &t.kit.c;
    let mut head = row()
        .key(format!("{key}-header"))
        .role("row")
        .row_index(0)
        .sticky_top(t.layout.space.none)
        .fill(c.layer_02)
        .border_sides([0.0, 0.0, t.layout.hairline, 0.0], c.border_muted);
    for (i, column) in columns.iter().enumerate() {
        let style = TextRole::BodyStrong.style(t, SizeClass::Regular);
        let words = text(column.label.clone())
            .font(if column.numeric {
                tabular(style)
            } else {
                style
            })
            .color(c.text_base)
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
    let mut line = row()
        .key(format!("{key}-row-{r}"))
        .role("row")
        .row_index(r + 1)
        .border_sides([0.0, 0.0, t.layout.hairline, 0.0], c.border_muted);
    if r % 2 == 1 {
        line = line.fill(c.layer_01);
    }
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

fn width(t: &Tokens, column: &TableColumn, rows: &[Vec<String>], at: usize) -> f32 {
    let longest = rows
        .iter()
        .filter_map(|r| r.get(at))
        .map(|v| v.chars().count())
        .chain(std::iter::once(column.label.chars().count()))
        .max()
        .unwrap_or(0);
    let size = TextRole::Body.style(t, SizeClass::Regular).size;
    let text = longest as f32 * size * ADVANCE;
    t.layout
        .space
        .sm
        .mul_add(2.0, text)
        .clamp(COLUMN_MIN, COLUMN_MAX)
}

#[must_use]
pub const fn tabular(style: TextStyle) -> TextStyle {
    TextStyle {
        features: TABULAR,
        ..style
    }
}

// Why: a figure as a reader expects it: whole numbers without a fraction,
// others to at most two places with trailing zeros dropped.
#[must_use]
pub fn figure(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    if value.fract().abs() < f64::EPSILON && value.abs() < 1e15 {
        return format!("{value:.0}");
    }
    // Why: a half is rounded away from zero, as a person reads a figure;
    // the formatter alone rounds a half to even.
    let rounded = (value * 100.0).round() / 100.0;
    let fixed = format!("{rounded:.2}");
    fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
}
