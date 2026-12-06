//! Every sheet intent in the command palette, and on a key where the grid
//! answers one, in the table shape the transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::format::NumberFormat;
use super::intent::SheetIntent;
use super::selection::GridStep;
use super::words::SheetWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for SheetIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn sheet_bindings(locale: Locale) -> Vec<Binding<SheetIntent>> {
    let l = locale;
    let mut all = vec![
        palette(SheetIntent::Move(GridStep::Up), W::CmdUp.text(l)),
        palette(SheetIntent::Move(GridStep::Down), W::CmdDown.text(l)),
        palette(SheetIntent::Move(GridStep::Left), W::CmdLeft.text(l)),
        palette(SheetIntent::Move(GridStep::Right), W::CmdRight.text(l)),
        chord(SheetIntent::Extend(GridStep::Down), "Shift+ArrowDown"),
        palette(SheetIntent::Extend(GridStep::Down), W::CmdExtend.text(l)),
        chord(SheetIntent::Edit, "F2"),
        palette(SheetIntent::Edit, W::CmdEdit.text(l)),
        palette(SheetIntent::Commit(GridStep::Down), W::CmdCommit.text(l)),
        palette(SheetIntent::Cancel, W::CmdCancel.text(l)),
        chord(SheetIntent::Clear, "Delete"),
        palette(SheetIntent::Clear, W::CmdClear.text(l)),
        chord(SheetIntent::Copy, "Mod+C"),
        palette(SheetIntent::Copy, W::CmdCopy.text(l)),
        chord(SheetIntent::Cut, "Mod+X"),
        palette(SheetIntent::Cut, W::CmdCut.text(l)),
        chord(SheetIntent::Paste, "Mod+V"),
        palette(SheetIntent::Paste, W::CmdPaste.text(l)),
        chord(SheetIntent::SelectAll, "Mod+A"),
        palette(SheetIntent::SelectAll, W::CmdSelectAll.text(l)),
        palette(SheetIntent::InsertRowAbove, W::CmdRowAbove.text(l)),
        palette(SheetIntent::InsertRowBelow, W::CmdRowBelow.text(l)),
        palette(SheetIntent::DeleteRow, W::CmdDeleteRow.text(l)),
        palette(SheetIntent::InsertColumnLeft, W::CmdColumnLeft.text(l)),
        palette(SheetIntent::InsertColumnRight, W::CmdColumnRight.text(l)),
        palette(SheetIntent::DeleteColumn, W::CmdDeleteColumn.text(l)),
        palette(SheetIntent::Widen, W::CmdWiden.text(l)),
        palette(SheetIntent::Narrow, W::CmdNarrow.text(l)),
        palette(SheetIntent::Taller, W::CmdTaller.text(l)),
        palette(SheetIntent::Shorter, W::CmdShorter.text(l)),
        palette(SheetIntent::AddSheet, W::CmdAddSheet.text(l)),
        palette(SheetIntent::RenameSheet, W::CmdRenameSheet.text(l)),
        palette(
            SheetIntent::EndRename { keep: true },
            W::CmdSaveSheetName.text(l),
        ),
        palette(
            SheetIntent::EndRename { keep: false },
            W::CmdKeepSheetName.text(l),
        ),
        palette(SheetIntent::DeleteSheet, W::CmdDeleteSheet.text(l)),
        chord(SheetIntent::NextSheet, "Ctrl+PageDown"),
        palette(SheetIntent::NextSheet, W::CmdNextSheet.text(l)),
        chord(SheetIntent::PreviousSheet, "Ctrl+PageUp"),
        palette(SheetIntent::PreviousSheet, W::CmdPreviousSheet.text(l)),
        palette(SheetIntent::CommentCells, W::CmdCommentCells.text(l)),
    ];
    let formats = [
        W::CmdFormatGeneral,
        W::CmdFormatNumber,
        W::CmdFormatCurrency,
        W::CmdFormatPercent,
        W::CmdFormatDate,
        W::CmdFormatScientific,
    ];
    for (format, word) in NumberFormat::NAMED.into_iter().zip(formats) {
        all.push(palette(SheetIntent::Format(format), word.text(l)));
    }
    all
}
