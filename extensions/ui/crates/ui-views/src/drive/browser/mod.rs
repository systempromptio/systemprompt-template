//! The Drive browser: a scope's documents in a list or a grid.
//!
//! Mine, Shared, Recent, a folder or a conversation, filtered by type and
//! owner and sorted, with New and Upload, per-file upload progress, each
//! document's menu (open, rename, move, copy, transfer, trash, restore,
//! share), selection with bulk actions, and the loading, empty, offline,
//! refused and failed states. A press never changes the Drive here; it hands
//! the host a [`BrowserIntent`].

mod bindings;
mod edits;
mod items;
mod menus;
mod model;
mod page;
mod strings;
mod toolbar;
mod uploads;

pub use bindings::browser_bindings;
pub use items::item_key;
pub use model::{
    BrowserFilters, BrowserItem, BrowserLayout, BrowserPage, BrowserScope, BrowserSort,
    BrowserUpload, DocType, Editing, FolderChoice, Owner, Thumb, UploadState,
};
pub use page::{BROWSER_KEY, drive_browser};

use systemprompt_ui_components::theme::rune::{El, TextEdit};

use crate::transcript::RowRef;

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
}

/// How a browser view hands an intent to the host's state.
pub type Send<S> = fn(&mut S, BrowserIntent);

/// The host's intent handler and its lenses onto the state the kit's
/// controls write: the filters and the rename field.
#[derive(Debug)]
pub struct BrowserHost<S> {
    pub send: Send<S>,
    pub filters: fn(&mut S) -> &mut BrowserFilters,
    pub rename: fn(&mut S, usize) -> &mut TextEdit,
}

impl<S> Clone for BrowserHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for BrowserHost<S> {}

/// What the host lends one frame of the browser: the rename field's text and
/// the slot it draws a ready thumbnail into.
pub struct BrowserInput<'a> {
    pub rename: &'a TextEdit,
    pub thumb: &'a dyn Fn(&RowRef) -> Option<El>,
}

impl std::fmt::Debug for BrowserInput<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserInput").finish_non_exhaustive()
    }
}
