//! The knowledge base's spaces and their document tree, as `DynWork`'s Brain
//! sidebar draws them.
//!
//! Each space opens on its documents, a folder or a document with children
//! opens on them as the host reads them, and the document open now is
//! marked. Where the space allows it a document moves by drag, or by Alt
//! with an arrow, on the kit's drag list; New document and New folder, a
//! rename in place on the kit's row editor, the trash and its restore. The
//! arrows, Home, End and Enter walk the tree. A press never changes the
//! knowledge base here; it hands the host a [`DocTreeIntent`].

mod bindings;
mod model;
mod rename;
mod rows;
mod shelf;
pub(crate) mod states;
mod view;
mod walk;

pub use bindings::doc_tree_bindings;
pub use model::{
    DocChildren, DocKind, DocTree, DocTreeNode, DocTreeSpace, TrashShelf, TrashedDocument,
};
pub use rows::row_key;
pub use view::{DOC_TREE_KEY, knowledge_tree};
pub use walk::{
    DocMove, LineKind, TreeLine, active_space, dropped, focus_after, space_lines, tree_lines,
};

use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key in the document tree asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocTreeIntent {
    Open(RowRef),
    Focus(RowRef),
    Expand(RowRef),
    Collapse(RowRef),
    FocusNext,
    FocusPrevious,
    FocusFirst,
    FocusLast,
    // Why: the space or folder the new document goes in.
    NewDocument(RowRef),
    NewFolder(RowRef),
    Rename(RowRef),
    SaveRename,
    CancelRename,
    Trash(RowRef),
    Restore(RowRef),
    ToggleTrash,
    Retry,
    RetryChildren(RowRef),
}

/// How the tree hands an intent to the host's state.
pub type TreeSend<S> = fn(&mut S, DocTreeIntent);

/// The host's intent handler and its lenses onto what the kit's controls
/// write: the drag in flight, the move it ends in, and the rename field.
#[derive(Debug)]
pub struct DocTreeHost<S> {
    pub send: TreeSend<S>,
    pub drag: fn(&mut S) -> &mut DragState,
    // Why: the drag list's indices are the active space's lines
    // ([`space_lines`]); [`dropped`] turns them into a [`DocMove`].
    pub moved: fn(&mut S, usize, usize),
    pub rename: fn(&mut S, usize) -> &mut TextEdit,
}

impl<S> Clone for DocTreeHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DocTreeHost<S> {}

/// What the host lends one frame of the tree.
#[derive(Debug, Clone, Copy)]
pub struct DocTreeInput<'a> {
    pub rename: &'a TextEdit,
    pub drag: &'a DragState,
    pub reduced_motion: bool,
}
