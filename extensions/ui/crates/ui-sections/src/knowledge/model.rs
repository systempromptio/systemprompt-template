//! What the knowledge base holds, as its pages draw it: spaces of nested
//! pages, a search hit, an answer with its sources, and one page as read.

use crate::row::RowRef;

/// One page of a space, placed under its parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageNode {
    pub id: RowRef,
    pub parent: Option<RowRef>,
    pub title: String,
}

/// One space and its pages; `may_write` says whether this account may add
/// to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceRow {
    pub id: RowRef,
    pub name: String,
    pub may_write: bool,
    pub nodes: Vec<PageNode>,
}

/// One search hit, its snippet in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub document: RowRef,
    pub title: String,
    pub snippet: String,
}

/// What a question came back with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    // Why: the answer's text and the sources it cites, by their number.
    Answered {
        text: String,
        sources: Vec<(u32, SearchHit)>,
    },
    NotFound,
}

/// One page as read: its Markdown in one language, the languages it has,
/// and the revision an edit is saved against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRead {
    pub id: RowRef,
    pub title: String,
    pub lang: String,
    pub langs: Vec<String>,
    pub body: String,
    pub revision: u32,
    pub may_write: bool,
}
