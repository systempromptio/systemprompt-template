//! Every word the spreadsheet shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    // Why: one key per word or sentence the spreadsheet draws.
    pub(crate) enum SheetWords {
        Grid,
        Toolbar,
        FormulaBar,
        CellRef,
        EditCell,
        Tabs,
        SheetDefault,
        AddSheet,
        RenameField,
        ReadOnly,
        Rows,
        Columns,
        Formats,
        FormatGeneral,
        FormatNumber,
        FormatCurrency,
        FormatPercent,
        FormatDate,
        FormatScientific,
        FormatCustom,
        ColumnHead,
        RowHead,
        ResizeColumn,
        ResizeRow,
        CmdUp,
        CmdDown,
        CmdLeft,
        CmdRight,
        CmdExtend,
        CmdEdit,
        CmdCommit,
        CmdCancel,
        CmdClear,
        CmdCopy,
        CmdCut,
        CmdPaste,
        CmdSelectAll,
        CmdRowAbove,
        CmdRowBelow,
        CmdDeleteRow,
        CmdColumnLeft,
        CmdColumnRight,
        CmdDeleteColumn,
        CmdFormatGeneral,
        CmdFormatNumber,
        CmdFormatCurrency,
        CmdFormatPercent,
        CmdFormatDate,
        CmdFormatScientific,
        CmdWiden,
        CmdNarrow,
        CmdTaller,
        CmdShorter,
        CmdAddSheet,
        CmdRenameSheet,
        CmdSaveSheetName,
        CmdKeepSheetName,
        CmdDeleteSheet,
        CmdNextSheet,
        CmdPreviousSheet,
        PeerAt,
        CmdCommentCells,
        CommentWithheld,
    }
}

impl Catalogue for SheetWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SheetWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<SheetWords>();
    }
}
