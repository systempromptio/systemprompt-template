//! What a key, a press or the command palette asks the sheet to do, and
//! what the host must do for it that the sheet cannot.

use super::format::NumberFormat;
use super::selection::GridStep;

/// A request the sheet's state answers through `SheetState::apply`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SheetIntent {
    Move(GridStep),
    Extend(GridStep),
    Edit,
    Commit(GridStep),
    Cancel,
    Clear,
    Copy,
    Cut,
    Paste,
    SelectAll,
    InsertRowAbove,
    InsertRowBelow,
    DeleteRow,
    InsertColumnLeft,
    InsertColumnRight,
    DeleteColumn,
    Format(NumberFormat),
    Widen,
    Narrow,
    Taller,
    Shorter,
    AddSheet,
    RenameSheet,
    DeleteSheet,
    NextSheet,
    PreviousSheet,
    EndRename { keep: bool },
    CommentCells,
}

/// What the tabs and the grid report that no person asked for by name: a tab
/// dragged to another place, text the platform pasted. It reaches the state
/// through `SheetState::report`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SheetReport {
    Moved { from: usize, to: usize },
    Pasted(String),
}

/// What the host does after an intent.
///
/// Put text on the clipboard, read the clipboard and hand it to
/// `SheetState::paste`, open a comment pinned to a cell range (or answer
/// `SheetState::withhold_comment`), or nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SheetEffect {
    #[default]
    Nothing,
    CopyText(String),
    ReadClipboard,
    CommentCells(super::peers::SheetCellRange),
}

/// The host's state as the sheet view reaches it: the sheet it holds and
/// where an intent and a report go.
///
/// The host answers an intent with `SheetState::apply`, doing the
/// [`SheetEffect`] it returns, and a [`SheetReport`] with
/// `SheetState::report`; either way the edits it queues leave with it.
pub trait SheetHost: 'static {
    fn sheet(&mut self) -> &mut super::SheetState;
    fn sheet_intent(&mut self, intent: SheetIntent);
    fn sheet_report(&mut self, report: SheetReport);
}
