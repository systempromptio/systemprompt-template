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
    // Why: what the tabs and the grid do with no key of their own goes
    // through the host like every other change, so the edit it queues
    // leaves with it and does not wait for the next intent.
    EndRename { keep: bool },
    MoveSheet { from: usize, to: usize },
    PasteText(String),
}

/// What the host does after an intent: put text on the clipboard, read the
/// clipboard and hand it to `SheetState::paste`, or nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SheetEffect {
    #[default]
    Nothing,
    CopyText(String),
    ReadClipboard,
}

/// The host's state as the sheet view reaches it: the sheet it holds and
/// where an intent goes. The host answers an intent with
/// `SheetState::apply` and does the [`SheetEffect`] it returns.
pub trait SheetHost: 'static {
    fn sheet(&mut self) -> &mut super::SheetState;
    fn sheet_intent(&mut self, intent: SheetIntent);
}
