//! Every browser intent on a key or in the command palette. An intent on one
//! document takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::BrowserWords as W;
use super::{BrowserIntent, BrowserSort};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for BrowserIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn browser_bindings(locale: Locale) -> Vec<Binding<BrowserIntent>> {
    let mut all = view_bindings(locale);
    all.extend(item_bindings(locale));
    all
}

// Why: the intents on the list as a whole: scopes, layout, sort, filters
// and New.
fn view_bindings(locale: Locale) -> Vec<Binding<BrowserIntent>> {
    let w = |word: W| word.text(locale);
    vec![
        palette(BrowserIntent::ShowMine, w(W::CmdMine)),
        palette(BrowserIntent::ShowShared, w(W::CmdShared)),
        palette(BrowserIntent::ShowRecent, w(W::CmdRecent)),
        palette(BrowserIntent::ShowConversation, w(W::CmdChat)),
        chord(BrowserIntent::Up, "Alt+Up"),
        palette(BrowserIntent::Up, w(W::CmdUp)),
        chord(BrowserIntent::Open, "Enter"),
        palette(BrowserIntent::Open, w(W::CmdOpen)),
        chord(BrowserIntent::ToggleLayout, "Mod+Alt+L"),
        palette(BrowserIntent::ToggleLayout, w(W::CmdLayout)),
        chord(BrowserIntent::CycleSort, "Mod+Alt+S"),
        palette(BrowserIntent::CycleSort, w(W::CmdSort)),
        palette(BrowserIntent::ToggleSortMenu, w(W::CmdSortMenu)),
        palette(
            BrowserIntent::SortBy(BrowserSort::Updated),
            w(W::CmdSortUpdated),
        ),
        palette(BrowserIntent::SortBy(BrowserSort::Name), w(W::CmdSortName)),
        palette(BrowserIntent::SortBy(BrowserSort::Type), w(W::CmdSortType)),
        chord(BrowserIntent::ToggleFilters, "Mod+Alt+F"),
        palette(BrowserIntent::ToggleFilters, w(W::CmdFilters)),
        palette(BrowserIntent::Refilter, w(W::CmdFilter)),
        palette(BrowserIntent::ClearFilters, w(W::CmdClearFilters)),
        chord(BrowserIntent::ToggleNewMenu, "Mod+Alt+N"),
        palette(BrowserIntent::ToggleNewMenu, w(W::CmdNewMenu)),
        palette(BrowserIntent::NewDocument, w(W::CmdNewDocument)),
        palette(BrowserIntent::NewSheet, w(W::CmdNewSheet)),
        palette(BrowserIntent::NewSlides, w(W::CmdNewSlides)),
        chord(BrowserIntent::NewFolder, "Mod+Shift+N"),
        palette(BrowserIntent::NewFolder, w(W::CmdNewFolder)),
    ]
}

// Why: the intents on the focused or selected documents and the page's
// notices, uploads and sync.
fn item_bindings(locale: Locale) -> Vec<Binding<BrowserIntent>> {
    let w = |word: W| word.text(locale);
    vec![
        chord(BrowserIntent::Upload, "Mod+U"),
        palette(BrowserIntent::Upload, w(W::CmdUpload)),
        palette(BrowserIntent::CancelUpload, w(W::CmdCancelUpload)),
        palette(BrowserIntent::RetryUpload, w(W::CmdRetryUpload)),
        palette(BrowserIntent::DismissUpload, w(W::CmdDismissUpload)),
        chord(BrowserIntent::OpenMenu, "Shift+F10"),
        palette(BrowserIntent::OpenMenu, w(W::CmdMenu)),
        chord(BrowserIntent::CloseMenu, "Escape"),
        palette(BrowserIntent::CloseMenu, w(W::CmdCloseMenu)),
        chord(BrowserIntent::Rename, "F2"),
        palette(BrowserIntent::Rename, w(W::CmdRename)),
        chord(BrowserIntent::SaveRename, "Mod+Enter"),
        palette(BrowserIntent::SaveRename, w(W::CmdSaveRename)),
        palette(BrowserIntent::CancelRename, w(W::CmdCancelRename)),
        chord(BrowserIntent::Move, "Mod+Shift+M"),
        palette(BrowserIntent::Move, w(W::CmdMove)),
        palette(BrowserIntent::MoveTo, w(W::CmdMoveTo)),
        palette(BrowserIntent::CancelMove, w(W::CmdCancelMove)),
        chord(BrowserIntent::Copy, "Mod+D"),
        palette(BrowserIntent::Copy, w(W::CmdCopy)),
        palette(BrowserIntent::Transfer, w(W::CmdTransfer)),
        chord(BrowserIntent::Trash, "Delete"),
        palette(BrowserIntent::Trash, w(W::CmdTrash)),
        palette(BrowserIntent::Restore, w(W::CmdRestore)),
        palette(BrowserIntent::Share, w(W::CmdShare)),
        palette(BrowserIntent::CopyLink, w(W::CmdCopyLink)),
        palette(BrowserIntent::ExportPdf, w(W::CmdExportPdf)),
        palette(BrowserIntent::ExportMarkdown, w(W::CmdExportMarkdown)),
        palette(BrowserIntent::AskAgent, w(W::CmdAskAgent)),
        chord(BrowserIntent::ToggleSelect, "Space"),
        palette(BrowserIntent::ToggleSelect, w(W::CmdSelect)),
        chord(BrowserIntent::SelectAll, "Mod+A"),
        palette(BrowserIntent::SelectAll, w(W::CmdSelectAll)),
        palette(BrowserIntent::ClearSelection, w(W::CmdClearSelection)),
        palette(BrowserIntent::TrashSelected, w(W::CmdTrashSelected)),
        palette(BrowserIntent::MoveSelected, w(W::CmdMoveSelected)),
        chord(BrowserIntent::Retry, "Mod+R"),
        palette(BrowserIntent::Retry, w(W::CmdReload)),
        palette(BrowserIntent::AskForAccess, w(W::CmdAsk)),
        palette(BrowserIntent::Search, w(W::CmdSearch)),
        palette(BrowserIntent::ClearSearch, w(W::CmdClearSearch)),
        palette(BrowserIntent::LoadMore, w(W::CmdLoadMore)),
        palette(BrowserIntent::DismissNotice, w(W::CmdDismissNotice)),
        palette(BrowserIntent::ChooseSyncFolder, w(W::CmdChooseSyncFolder)),
        palette(BrowserIntent::StopSync, w(W::CmdStopSync)),
        palette(BrowserIntent::RetrySync, w(W::CmdRetrySync)),
        palette(BrowserIntent::ToggleSyncIssues, w(W::CmdToggleSyncIssues)),
        palette(BrowserIntent::Resolve, w(W::CmdResolve)),
        palette(BrowserIntent::UndoTrash, w(W::CmdUndoTrash)),
        palette(BrowserIntent::RetryLeave, w(W::CmdRetryLeave)),
    ]
}
