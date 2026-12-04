//! The Drive browser: a scope's documents in a list or a grid.
//!
//! Mine, Shared, Recent, a folder or a conversation, searched, filtered by
//! type and owner and sorted, with the folders as rows that open and the path
//! back, New and Upload, per-file upload progress, each document's menu
//! (open, rename, move, copy, transfer, trash, restore, share), selection
//! with bulk actions, the sync's line and folder, what a change told, and the
//! loading, empty, offline, refused and failed states. A press never changes
//! the Drive here; it hands the host a [`BrowserIntent`].

mod bindings;
mod edits;
mod footer;
mod items;
mod menus;
mod model;
mod model_edits;
mod notice;
mod page;
mod scopes;
mod strings;
mod table;
mod toolbar;
mod uploads;

pub use bindings::browser_bindings;
pub use items::{glyph as kind_glyph, item_key};
pub use model::{
    Access, BrowserFilters, BrowserItem, BrowserLayout, BrowserOpen, BrowserPage, BrowserScope,
    BrowserSort, BrowserSync, DocType, Owner, Thumb,
};
pub use model_edits::{
    BrowserNotice, BrowserUpload, Editing, FolderChoice, NoticeVerb, UploadState,
};
pub use page::{BROWSER_KEY, drive_browser};

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::sync::SyncAct;
use crate::transcript::RowRef;

#[must_use]
pub fn untitled_folder(locale: Locale) -> &'static str {
    strings::BrowserWords::UntitledFolder.text(locale)
}

// Why: the name a new document of each kind starts with, as the Drive
// names it before the person gives it one.
#[must_use]
pub fn untitled(locale: Locale, kind: DocType) -> &'static str {
    let word = match kind {
        DocType::Folder => strings::BrowserWords::UntitledFolder,
        DocType::Sheet => strings::BrowserWords::UntitledSheet,
        DocType::Slides => strings::BrowserWords::UntitledDeck,
        _ => strings::BrowserWords::UntitledDocument,
    };
    word.text(locale)
}

pub const ROOT_ROW: &str = super::crumbs::ROOT_ID;

/// What a press or a key in the Drive browser asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserIntent {
    ShowMine,
    ShowShared,
    ShowRecent,
    ShowConversation,
    Up,
    Open(RowRef),
    ToggleLayout,
    CycleSort,
    ToggleSortMenu,
    SortBy(BrowserSort),
    ToggleFilters,
    Refilter,
    ClearFilters,
    ToggleNewMenu,
    NewDocument,
    NewSheet,
    NewSlides,
    NewFolder,
    Upload,
    CancelUpload(RowRef),
    RetryUpload(RowRef),
    DismissUpload(RowRef),
    OpenMenu(RowRef),
    CloseMenu,
    Rename(RowRef),
    SaveRename,
    CancelRename,
    Move(RowRef),
    MoveTo(RowRef),
    CancelMove,
    Copy(RowRef),
    Transfer(RowRef),
    Trash(RowRef),
    Restore(RowRef),
    Share(RowRef),
    CopyLink(RowRef),
    ToggleSelect(RowRef),
    SelectAll,
    ClearSelection,
    TrashSelected,
    MoveSelected,
    Retry,
    AskForAccess,
    Search,
    ClearSearch,
    LoadMore,
    DismissNotice,
    ChooseSyncFolder,
    StopSync,
    RetrySync,
    ToggleSyncIssues,
    Resolve(RowRef),
    UndoTrash,
    RetryLeave,
}

impl From<SyncAct> for BrowserIntent {
    fn from(act: SyncAct) -> Self {
        match act {
            SyncAct::Retry => Self::RetrySync,
            SyncAct::ToggleIssues => Self::ToggleSyncIssues,
            SyncAct::Resolve(row) => Self::Resolve(row),
            SyncAct::ChooseFolder => Self::ChooseSyncFolder,
            SyncAct::Stop => Self::StopSync,
        }
    }
}

/// How a browser view hands an intent to the host's state.
pub type Send<S> = fn(&mut S, BrowserIntent);

/// The host's intent handler and its lenses onto the state the kit's
/// controls write: the filters, the rename field and the search field.
#[derive(Debug)]
pub struct BrowserHost<S> {
    pub send: Send<S>,
    pub filters: fn(&mut S) -> &mut BrowserFilters,
    pub rename: fn(&mut S) -> &mut TextEdit,
    pub search: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for BrowserHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for BrowserHost<S> {}

/// What the host lends one frame of the browser: the rename and search
/// fields' text and the slot it draws a ready thumbnail into.
pub struct BrowserInput<'a> {
    pub rename: &'a TextEdit,
    pub search: &'a TextEdit,
    pub thumb: &'a dyn Fn(&RowRef) -> Option<El>,
}

impl std::fmt::Debug for BrowserInput<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserInput").finish_non_exhaustive()
    }
}
