//! What the document tree draws, as the host hands it over: the spaces the
//! reader reaches, each with its documents as far as they are read, which
//! rows are open, the document open now, the row the keyboard is on, the
//! row being renamed, and the trash.

use systemprompt_ui_components::locale::Locale;

use crate::knowledge::model::{KnowledgeRead, KnowledgeRight, SpaceOrigin};
use crate::transcript::RowRef;

/// The spaces and their documents as the tree draws them.
#[derive(Debug, Clone, Default)]
pub struct DocTree {
    pub locale: Locale,
    pub read: KnowledgeRead,
    pub spaces: Vec<DocTreeSpace>,
    pub expanded: Vec<RowRef>,
    pub current: Option<RowRef>,
    pub focus: Option<RowRef>,
    pub renaming: Option<RowRef>,
    pub trash: TrashShelf,
    // Why: the footer says who the tree is read as, as DynWork does.
    pub user: Option<String>,
}

impl DocTree {
    #[must_use]
    pub fn new(read: KnowledgeRead) -> Self {
        Self {
            read,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn is_open(&self, id: &RowRef) -> bool {
        self.expanded.contains(id)
    }
}

/// One space and its top documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocTreeSpace {
    pub id: RowRef,
    pub name: String,
    pub origin: SpaceOrigin,
    pub right: KnowledgeRight,
    pub documents: DocChildren,
}

impl DocTreeSpace {
    // Why: a mirrored space is moved at its source; elsewhere the reader
    // moves documents where they may write.
    #[must_use]
    pub const fn allows_moves(&self) -> bool {
        !self.origin.read_only() && self.right.can_write()
    }
}

/// A document or a folder of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocTreeNode {
    pub id: RowRef,
    pub title: String,
    pub kind: DocKind,
    pub right: KnowledgeRight,
    pub children: DocChildren,
}

impl DocTreeNode {
    // Why: a folder always opens; a document opens when it has children
    // or the host has not read them yet.
    #[must_use]
    pub const fn expandable(&self) -> bool {
        matches!(self.kind, DocKind::Folder)
            || !matches!(&self.children, DocChildren::Ready(list) if list.is_empty())
    }
}

/// Whether a row holds a document or groups others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocKind {
    #[default]
    Document,
    Folder,
}

/// The children of a space or a row, read when the row first opens.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DocChildren {
    #[default]
    Unread,
    Loading,
    Ready(Vec<DocTreeNode>),
    Failed,
}

impl DocChildren {
    #[must_use]
    pub fn nodes(&self) -> &[DocTreeNode] {
        match self {
            Self::Ready(list) => list,
            _ => &[],
        }
    }
}

/// The trash under the tree: whether it shows and what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrashShelf {
    pub open: bool,
    pub items: Vec<TrashedDocument>,
}

/// A document in the trash and the space it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashedDocument {
    pub id: RowRef,
    pub title: String,
    pub space: String,
    pub can_restore: bool,
}
