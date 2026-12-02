//! The workbook between core's replica and the sheet view: sheets read
//! into typed pages, and each edit the grid queues written into the replica.

use systemprompt_drive::collab::sheet::{LiveCellWrite, LiveSheet, SheetAxis};
use systemprompt_drive::collab::{LiveModelError, LiveReplica};
use systemprompt_ui_views::sheet::{SheetCellInput, SheetEdit, SheetLine, SheetPage};

#[must_use]
pub fn pages(replica: &LiveReplica) -> Vec<SheetPage> {
    replica.read_sheets().into_iter().map(page).collect()
}

fn page(sheet: LiveSheet) -> SheetPage {
    SheetPage {
        id: sheet.id,
        name: sheet.name,
        rows: sheet.rows.len(),
        cols: sheet.cols.len(),
        cells: sheet
            .cells
            .into_iter()
            .map(|(at, cell)| {
                let input = SheetCellInput {
                    input: cell.input,
                    fmt: cell.fmt,
                    style: cell.style,
                };
                (at, input)
            })
            .collect(),
    }
}

const fn axis(line: SheetLine) -> SheetAxis {
    match line {
        SheetLine::Rows => SheetAxis::Rows,
        SheetLine::Cols => SheetAxis::Cols,
    }
}

pub fn write(replica: &mut LiveReplica, edit: &SheetEdit) -> Result<(), LiveModelError> {
    match edit {
        SheetEdit::WriteCells { sheet, writes } => {
            let writes: Vec<LiveCellWrite> = writes
                .iter()
                .map(|w| LiveCellWrite {
                    row: w.row,
                    col: w.col,
                    value: w.value.clone(),
                })
                .collect();
            replica.write_cells(sheet, &writes)
        },
        SheetEdit::SetFormat {
            sheet,
            cells,
            format,
        } => replica.set_cell_format(sheet, cells, Some(format.code())),
        SheetEdit::InsertLine { sheet, line, at } => {
            replica.insert_sheet_line(sheet, axis(*line), *at).map(drop)
        },
        SheetEdit::DeleteLine { sheet, line, at } => {
            replica.delete_sheet_line(sheet, axis(*line), *at)
        },
        SheetEdit::AddSheet { name } => replica.add_sheet(name).map(drop),
        SheetEdit::RenameSheet { sheet, name } => replica.rename_sheet(sheet, name),
        SheetEdit::MoveSheet { sheet, to } => replica.move_sheet(sheet, *to),
        SheetEdit::DeleteSheet { sheet } => replica.delete_sheet(sheet),
    }
}
