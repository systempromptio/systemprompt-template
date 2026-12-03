//! A column of a [`TableView`](super::TableView), a row of it and what one
//! of its cells holds.

use crate::theme::rune::El;

/// How wide a column is: a fixed width the caller reads from the theme, or a
/// share of the room the fixed columns leave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnWidth {
    Fixed(f32),
    Flex(f32),
}

/// Whether a column stays when the table is narrow: a secondary column is
/// dropped in the compact size class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColumnPriority {
    #[default]
    Essential,
    Secondary,
}

/// The order a sorted column holds its rows in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// One column: its key, its heading, its width, whether its values are
/// figures, its priority and whether it sorts.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewColumn {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) width: ColumnWidth,
    pub(super) numeric: bool,
    pub(super) priority: ColumnPriority,
    pub(super) sortable: bool,
    pub(super) sorted: Option<SortDirection>,
}

impl ViewColumn {
    pub fn new(key: impl Into<String>, label: impl Into<String>, width: ColumnWidth) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            width,
            numeric: false,
            priority: ColumnPriority::Essential,
            sortable: false,
            sorted: None,
        }
    }

    #[must_use]
    pub const fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    #[must_use]
    pub const fn priority(mut self, priority: ColumnPriority) -> Self {
        self.priority = priority;
        self
    }

    #[must_use]
    pub const fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    #[must_use]
    pub const fn sorted(mut self, direction: Option<SortDirection>) -> Self {
        self.sortable = true;
        self.sorted = direction;
        self
    }

    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    pub(super) fn shown(&self, compact: bool) -> bool {
        !compact || self.priority == ColumnPriority::Essential
    }
}

/// What a cell holds: display text, or any element with the words a screen
/// reader says for it.
pub enum Cell {
    Text(String),
    Element { label: String, body: El },
}

crate::opaque_debug!(Cell);

impl Cell {
    pub fn element(label: impl Into<String>, body: El) -> Self {
        Self::Element {
            label: label.into(),
            body,
        }
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

/// One record: its id (handed to the select and activate intents), the name
/// a screen reader says for it, its cells in column order and whether it is
/// selected. A short row leaves its last cells blank.
pub struct ViewRow {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) cells: Vec<Cell>,
    pub(super) selected: bool,
}

crate::opaque_debug!(ViewRow);

impl ViewRow {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            cells: Vec::new(),
            selected: false,
        }
    }

    #[must_use]
    pub fn cell(mut self, cell: impl Into<Cell>) -> Self {
        self.cells.push(cell.into());
        self
    }

    #[must_use]
    pub fn cells(mut self, cells: Vec<Cell>) -> Self {
        self.cells = cells;
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
