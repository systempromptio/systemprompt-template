//! Knowledge on the Drive, reached from the Brain page.
//!
//! A knowledge node is a Drive folder holding one Drive document per
//! language. The view lists the knowledge folders as a tree, opens the
//! document for the person's language (English, marked not translated, when
//! there is none), and shows the folder's access as levels, read-only unless
//! the person may share it.
//!
//! The host keeps a [`KnowledgeStore`], hands the view a [`KnowledgePage`]
//! and lends it a [`KnowledgeHost`]; a press hands the host a
//! [`KnowledgeIntent`].

mod access;
mod bindings;
mod body;
mod document;
mod model;
mod page;
mod state;
mod store;
pub(crate) mod strings;
mod tree;

pub use bindings::knowledge_bindings_in;
pub use model::{
    KnowledgeListing, KnowledgeNode, ListedDocument, ListedFolder, NodeDocument, Picked,
    access_level, can_change, language_of, nodes,
};
pub use page::{ENTRY_KEY, KNOWLEDGE_KEY, brain_entry, entry, knowledge_page, node_key};
pub use state::{
    AccessLine, KnowledgeAccess, KnowledgeBody, KnowledgeOpen, KnowledgePage, KnowledgeRead,
};
pub use store::KnowledgeStore;

use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeIntent {
    Back,
    OpenNode(RowRef),
    CloseNode,
    Retry,
    ManageAccess(RowRef),
}

pub type KnowledgeDispatch<S> = fn(&mut S, KnowledgeIntent);

#[derive(Debug)]
pub struct KnowledgeHost<S> {
    pub send: KnowledgeDispatch<S>,
}

impl<S> Clone for KnowledgeHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for KnowledgeHost<S> {}
