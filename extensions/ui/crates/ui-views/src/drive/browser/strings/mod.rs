//! Every word the Drive browser shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the Drive browser draws.
    pub(crate) enum BrowserWords {
        Drive,
        Scopes,
        ScopeMine,
        ScopeShared,
        ScopeRecent,
        ScopeChat,
        Up,
        FolderTitle,
        Filters,
        FilterType,
        FilterOwner,
        ClearFilters,
        OwnerMe,
        TypeDocument,
        TypeSheet,
        TypeSlides,
        TypePdf,
        TypeMarkdown,
        TypeHtml,
        TypeImage,
        TypeFolder,
        TypeOther,
        ViewList,
        ViewGrid,
        SortBy,
        SortUpdated,
        SortName,
        SortType,
        New,
        NewDocument,
        NewSheet,
        NewSlides,
        NewFolder,
        Upload,
        Uploads,
        Uploading,
        Uploaded,
        UploadFailed,
        CancelUpload,
        RetryUpload,
        DismissUpload,
        More,
        Open,
        Rename,
        Move,
        Copy,
        Transfer,
        Trash,
        Restore,
        Share,
        CopyLink,
        RenameField,
        RenameSave,
        RenameCancel,
        MoveTitle,
        MoveRoot,
        MoveCancel,
        Select,
        SelectedOne,
        SelectedOther,
        SelectAll,
        ClearSelection,
        Items,
        Loading,
        EmptyFolder,
        EmptyMine,
        EmptyShared,
        EmptyRecent,
        EmptyChat,
        NoMatches,
        OwnedBy,
        Updated,
        Trashed,
        ThumbLoading,
        Unavailable,
        Retry,
        NextLoad,
        OfflineTitle,
        Offline,
        DeniedTitle,
        Denied,
        DeniedRule,
        NextDenied,
        AskAccess,
        CmdMine,
        CmdShared,
        CmdRecent,
        CmdChat,
        CmdUp,
        CmdOpen,
        CmdLayout,
        CmdSort,
        CmdFilters,
        CmdFilter,
        CmdClearFilters,
        CmdNewMenu,
        CmdNewDocument,
        CmdNewSheet,
        CmdNewSlides,
        CmdNewFolder,
        CmdUpload,
        CmdCancelUpload,
        CmdRetryUpload,
        CmdDismissUpload,
        CmdMenu,
        CmdCloseMenu,
        CmdRename,
        CmdSaveRename,
        CmdCancelRename,
        CmdMove,
        CmdMoveTo,
        CmdCancelMove,
        CmdCopy,
        CmdTransfer,
        CmdTrash,
        CmdRestore,
        CmdShare,
        CmdCopyLink,
        CmdSelect,
        CmdSelectAll,
        CmdClearSelection,
        CmdTrashSelected,
        CmdMoveSelected,
        CmdReload,
        CmdAsk,
    }
}

impl Catalogue for BrowserWords {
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
    use super::BrowserWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<BrowserWords>();
    }
}
