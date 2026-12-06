//! The spreadsheet, as the web workspace draws it:
//!
//! a formula bar over a grid virtualised on both axes, its column and row
//! headers frozen, cell selection and ranges, a draft typed in a kit field
//! in the cell or the bar, formulas computed with `IronCalc`, number
//! formats, resizable lines, inserted and deleted rows and columns, sheet
//! tabs that add, rename, reorder and delete, copy and paste of ranges,
//! errors drawn as the engine reports them, read-only mode by access, each
//! cell's stored look in the theme's tones, other people's selected cells,
//! and a comment asked for on the selected range.
//! The workbook arrives as typed cells; every change leaves as a typed
//! [`SheetEdit`].

mod act;
mod axis;
mod bar;
mod bindings;
mod book;
mod calc;
mod clip;
mod format;
mod grid;
mod heads;
mod intent;
mod keys;
mod look;
mod model;
mod peers;
mod scroll;
mod selection;
mod state;
mod style;
mod tabs;
mod view;
mod words;

pub use bindings::sheet_bindings;
pub use calc::{CellShown, SheetCalcError, ShownKind};
pub use format::NumberFormat;
pub use intent::{SheetEffect, SheetHost, SheetIntent, SheetReport};
pub use model::{SheetAccess, SheetCellInput, SheetCellWrite, SheetEdit, SheetLine, SheetPage};
pub use peers::{SheetCellRange, SheetPeer};
pub use selection::{GridPos, GridRange, GridSelection, GridStep, cell_ref, column_name};
pub use state::SheetState;
pub use style::{CellFace, CellLook, CellRule, CellTone};
pub use view::{SHEET_KEY, sheet_view};
