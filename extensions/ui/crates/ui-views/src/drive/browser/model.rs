//! What the Drive browser draws, as the host hands it over: the scope, the
//! documents in it with their owner, type and thumbnail, the filters, the
//! layout and order, the selection, the open menu, the uploads in flight and
//! the edit in progress.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;

use super::super::model::{Crumb, DriveRead, SyncFolder, SyncProgress, When};
use super::model_edits::{BrowserNotice, BrowserUpload, Editing};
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
    // Why: the names of the people with the document open for editing now,
    // drawn as faces on its row.
    pub editors: Vec<String>,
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

/// Which filter's menu is open in the toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMenu {
    Type,
    Owner,
}

/// The type and owner filters, as the kit's multiselect holds them, and the
/// one filter menu open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserFilters {
    pub types: Pick,
    pub owners: Pick,
    pub menu: Option<FilterMenu>,
}

impl Default for BrowserFilters {
    fn default() -> Self {
        Self {
            types: Pick::All,
            owners: Pick::All,
            menu: None,
        }
    }
}

/// The sync under the documents: how far it has got, the folder it keeps on
/// this device, and whether its problem rows are open.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowserSync {
    pub progress: SyncProgress,
    pub folder: SyncFolder,
    pub issues_open: bool,
}

/// Which of the head's menus is open: the sort menu and the New menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BrowserOpen {
    pub sort: bool,
    pub new: bool,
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
    // Why: the order runs from the last; a header shows which way.
    pub descending: bool,
    pub filters: BrowserFilters,
    pub open: BrowserOpen,
    pub owners: Vec<String>,
    pub selected: Vec<RowRef>,
    pub menu: Option<RowRef>,
    pub uploads: Vec<BrowserUpload>,
    pub editing: Editing,
    pub width: f32,
    pub ask: bool,
    // Why: the folders from the Drive's root to the open one, the root left
    // out; the head draws them as the way back.
    pub path: Vec<Crumb>,
    pub notice: Option<BrowserNotice>,
    pub more: bool,
    pub sync: BrowserSync,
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
            descending: false,
            filters: BrowserFilters::default(),
            open: BrowserOpen::default(),
            owners: Vec::new(),
            selected: Vec::new(),
            menu: None,
            uploads: Vec::new(),
            editing: Editing::default(),
            width,
            ask: false,
            path: Vec::new(),
            notice: None,
            more: false,
            sync: BrowserSync::default(),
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

    // Why: every row shown is picked; rows not shown never count.
    #[must_use]
    pub fn all_selected(&self) -> bool {
        !self.items.is_empty() && self.items.iter().all(|i| self.is_selected(&i.id))
    }

    #[must_use]
    pub fn filtered(&self) -> bool {
        self.filters.types != Pick::All || self.filters.owners != Pick::All
    }
}
