//! The workbook as it arrives from the document: typed sheets of typed cells,
//! and the typed edits that leave for it.

use std::collections::BTreeMap;

use systemprompt_identifiers::DocumentNodeId;

use super::format::NumberFormat;

/// One cell as the document holds it: what was typed (a formula starts with
/// `=`), its number format code and its stored style.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
// Why: lint-ok: core-duplicate the sheet view's cell input; ui-views links no domain drive sheet
pub struct SheetCellInput {
    pub input: String,
    pub fmt: Option<String>,
    pub style: Option<String>,
}

/// One sheet of the workbook: its id, its name when it has one, its extent
/// and its cells by zero-based row and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetPage {
    pub id: DocumentNodeId,
    pub name: Option<String>,
    pub rows: usize,
    pub cols: usize,
    pub cells: BTreeMap<(usize, usize), SheetCellInput>,
}

impl SheetPage {
    #[must_use]
    pub fn input(&self, row: usize, col: usize) -> &str {
        self.cells.get(&(row, col)).map_or("", |c| c.input.as_str())
    }
}

/// Which axis of a sheet an insert or a delete addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SheetLine {
    Rows,
    Cols,
}

/// One cell input to write; an empty value clears the cell.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the sheet view's cell write; ui-views links no domain drive sheet
pub struct SheetCellWrite {
    pub row: usize,
    pub col: usize,
    pub value: String,
}

/// A change the grid asks the document to make, in the order made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetEdit {
    WriteCells {
        sheet: DocumentNodeId,
        writes: Vec<SheetCellWrite>,
    },
    SetFormat {
        sheet: DocumentNodeId,
        cells: Vec<(usize, usize)>,
        format: NumberFormat,
    },
    InsertLine {
        sheet: DocumentNodeId,
        line: SheetLine,
        at: usize,
    },
    DeleteLine {
        sheet: DocumentNodeId,
        line: SheetLine,
        at: usize,
    },
    AddSheet {
        name: String,
    },
    RenameSheet {
        sheet: DocumentNodeId,
        name: String,
    },
    MoveSheet {
        sheet: DocumentNodeId,
        to: usize,
    },
    DeleteSheet {
        sheet: DocumentNodeId,
    },
}

/// Whether the reader may change the workbook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetAccess {
    #[default]
    Edit,
    View,
}

// Why: a cell's position after a line is inserted or deleted at `at`;
// none when the deleted line held it.
pub(super) const fn shifted(index: usize, at: usize, insert: bool) -> Option<usize> {
    if index < at {
        Some(index)
    } else if insert {
        Some(index + 1)
    } else if index == at {
        None
    } else {
        Some(index - 1)
    }
}

pub(super) fn shift_cells(page: &mut SheetPage, line: SheetLine, at: usize, insert: bool) {
    let cells = std::mem::take(&mut page.cells);
    page.cells = cells
        .into_iter()
        .filter_map(|((row, col), cell)| {
            let moved = match line {
                SheetLine::Rows => shifted(row, at, insert).map(|r| (r, col)),
                SheetLine::Cols => shifted(col, at, insert).map(|c| (row, c)),
            };
            moved.map(|key| (key, cell))
        })
        .collect();
    let extent = match line {
        SheetLine::Rows => &mut page.rows,
        SheetLine::Cols => &mut page.cols,
    };
    *extent = if insert {
        *extent + 1
    } else {
        extent.saturating_sub(1).max(1)
    };
}
