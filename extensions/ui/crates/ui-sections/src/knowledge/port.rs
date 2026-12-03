//! The one port a host serves for the knowledge base: lend the section's
//! state and carry out a request. What it heard back comes in as an answer.

use super::model::{PageRead, Reply, SearchHit, SpaceRow};
use super::problem::KnowledgeProblem;
use super::state::KnowledgeState;
use crate::row::RowRef;

/// What the section asks its host to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeRequest {
    Tree,
    Read {
        document: RowRef,
        lang: Option<String>,
    },
    // Why: the open page was put away; a host that pushed it takes it down.
    Close,
    Search(String),
    Ask(String),
    Create {
        space: RowRef,
        parent: Option<RowRef>,
        title: String,
    },
    Save {
        document: RowRef,
        lang: String,
        revision: u32,
        title: String,
        body: String,
    },
    Bin(RowRef),
}

impl KnowledgeRequest {
    // Why: what a refusal of this request answers; putting the open page
    // away is never refused.
    #[must_use]
    pub const fn asked(&self) -> Option<Asked> {
        match self {
            Self::Tree => Some(Asked::Tree),
            Self::Read { .. } => Some(Asked::Read),
            Self::Close => None,
            Self::Search(_) => Some(Asked::Search),
            Self::Ask(_) => Some(Asked::Ask),
            Self::Create { .. } => Some(Asked::Create),
            Self::Save { .. } => Some(Asked::Save),
            Self::Bin(_) => Some(Asked::Bin),
        }
    }
}

/// The request a refusal answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Asked {
    Tree,
    Read,
    Search,
    Ask,
    Create,
    Save,
    Bin,
}

/// A change the instance took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrote {
    // Why: the new page as the instance holds it, to open.
    Created(Box<PageRead>),
    Saved(Box<PageRead>),
    Binned(RowRef),
}

/// What a host heard back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeAnswer {
    Tree(Vec<SpaceRow>),
    Read(Box<PageRead>),
    Found {
        hits: Vec<SearchHit>,
        // Why: the search ran on text alone; the page says so.
        text_only: bool,
    },
    Answered(Reply),
    Wrote(Wrote),
    Refused {
        asked: Asked,
        problem: KnowledgeProblem,
    },
}

/// The host of the knowledge base.
pub trait KnowledgePort {
    fn knowledge(&mut self) -> &mut KnowledgeState;
    fn request(&mut self, request: KnowledgeRequest);
}
