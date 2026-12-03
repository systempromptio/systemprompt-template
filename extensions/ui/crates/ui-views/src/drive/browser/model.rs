//! What the Drive browser draws, as the host hands it over: the scope, the
//! documents in it with their owner, type and thumbnail, the filters, the
//! layout and order, the selection, the open menu, the uploads in flight and
//! the edit in progress.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;

use super::super::model::{Crumb, DriveRead, SyncFolder, SyncProgress, When};
use crate::transcript::RowRef;

/// Which documents the browser lists.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BrowserScope {
    #[default]
    Mine,
    Shared,
    Recent,
    Folder {
        id: RowRef,
        name: String,
    },
    Conversation {
        id: RowRef,
        title: String,
    },
}

/// What a document is, as the type filter and the New menu name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocType {
    Document,
    Sheet,
    Slides,
    Pdf,
    Markdown,
    Html,
    Image,
    Folder,
    Other,
}

impl DocType {
    pub const ALL: [Self; 9] = [
        Self::Document,
        Self::Sheet,
        Self::Slides,
        Self::Pdf,
        Self::Markdown,
        Self::Html,
        Self::Image,
        Self::Folder,
        Self::Other,
    ];

    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Sheet => "sheet",
            Self::Slides => "slides",
            Self::Pdf => "pdf",
            Self::Markdown => "markdown",
            Self::Html => "html",
            Self::Image => "image",
            Self::Folder => "folder",
            Self::Other => "other",
        }
    }
}

/// Who owns a document. A name the host has not read yet is `Unknown`, and
/// the row then says nothing of its owner rather than something else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    Me,
    Person(String),
    Unknown,
}

/// What a person may do with a document they do not own, as a quiet label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Share,
    Edit,
    Comment,
    View,
}

/// Where a document's thumbnail stands; the host draws a ready one into the
/// slot the view leaves for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Thumb {
    #[default]
    None,
    Loading,
    Ready,
}

/// One document or folder in the browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserItem {
    pub id: RowRef,
    pub name: String,
    pub kind: DocType,
    pub owner: Owner,
    pub access: Option<Access>,
    pub modified: When,
    pub trashed: bool,
    pub can_edit: bool,
    // Why: deleting and handing over a document both need the owner's level,
    // so one flag offers Move to trash and Transfer.
    pub can_trash: bool,
    pub thumb: Thumb,
}

/// List or grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowserLayout {
    #[default]
    List,
    Grid,
}

/// The browser's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowserSort {
    #[default]
    Updated,
    Name,
    Type,
}

/// The type and owner filters, as the kit's multiselect holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserFilters {
    pub types: Pick,
    pub owners: Pick,
}

impl Default for BrowserFilters {
    fn default() -> Self {
        Self {
            types: Pick::All,
            owners: Pick::All,
        }
    }
}

/// Where one upload stands.
#[derive(Debug, Clone, PartialEq)]
pub enum UploadState {
    Sending { fraction: f32 },
    Done,
    Failed { cause: String },
}

/// One file on its way to the Drive.
#[derive(Debug, Clone, PartialEq)]
pub struct BrowserUpload {
    pub id: RowRef,
    pub name: String,
    pub state: UploadState,
}

/// A folder the move picker offers, at its depth under the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderChoice {
    pub id: RowRef,
    pub name: String,
    pub depth: u32,
}

/// The edit in progress on the browser, if any.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Editing {
    #[default]
    Idle,
    Rename(RowRef),
    Move {
        items: Vec<RowRef>,
        folders: Vec<FolderChoice>,
    },
}

/// What the browser tells after a change: documents moved to the trash,
/// which one press brings back (`name` is the first's), or why a change did
/// not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserNotice {
    Trashed { items: Vec<RowRef>, name: String },
    Failed { verb: NoticeVerb, cause: String },
}

/// The change a failure met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeVerb {
    Rename,
    Move,
    Trash,
    Restore,
    Copy,
    NewFolder,
}

/// The whole browser as the host hands it to the view.
#[derive(Debug, Clone, PartialEq)]
pub struct BrowserPage {
    pub locale: Locale,
    pub read: DriveRead,
    pub scope: BrowserScope,
    pub chat: bool,
    pub items: Vec<BrowserItem>,
    pub layout: BrowserLayout,
    pub sort: BrowserSort,
    pub filters: BrowserFilters,
    pub filters_open: bool,
    pub owners: Vec<String>,
    pub selected: Vec<RowRef>,
    pub menu: Option<RowRef>,
    pub new_open: bool,
    pub uploads: Vec<BrowserUpload>,
    pub editing: Editing,
    pub width: f32,
    pub ask: bool,
    // Why: the folders from the Drive's root to the open one, the root left
    // out; the head draws them as the way back.
    pub path: Vec<Crumb>,
    pub notice: Option<BrowserNotice>,
    pub more: bool,
    pub sync: SyncProgress,
    pub sync_folder: SyncFolder,
    pub issues_open: bool,
}

impl BrowserPage {
    #[must_use]
    pub fn new(read: DriveRead, width: f32) -> Self {
        Self {
            locale: Locale::En,
            read,
            scope: BrowserScope::default(),
            chat: false,
            items: Vec::new(),
            layout: BrowserLayout::default(),
            sort: BrowserSort::default(),
            filters: BrowserFilters::default(),
            filters_open: false,
            owners: Vec::new(),
            selected: Vec::new(),
            menu: None,
            new_open: false,
            uploads: Vec::new(),
            editing: Editing::default(),
            width,
            ask: false,
            path: Vec::new(),
            notice: None,
            more: false,
            sync: SyncProgress::default(),
            sync_folder: SyncFolder::default(),
            issues_open: false,
        }
    }

    #[must_use]
    pub fn is_selected(&self, id: &RowRef) -> bool {
        self.selected.contains(id)
    }

    // Why: a bulk action is offered only when every row selected allows it.
    #[must_use]
    pub fn selection_allows(&self, allows: fn(&BrowserItem) -> bool) -> bool {
        self.items
            .iter()
            .filter(|i| self.is_selected(&i.id))
            .all(allows)
    }

    #[must_use]
    pub fn filtered(&self) -> bool {
        self.filters != BrowserFilters::default()
    }
}
