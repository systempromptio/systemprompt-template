//! Everything a person can do in the knowledge base.

use crate::row::RowRef;

/// A press in the knowledge base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeIntent {
    Refresh,
    // Why: one level down: into a space, or into a page that has pages.
    Drill(RowRef),
    Up,
    Open(RowRef),
    Close,
    // Why: the open page in another of its languages, by its place in the
    // page's list.
    Language(usize),
    // Why: runs the typed query and asks for an answer beside the hits; an
    // empty query clears both.
    Search,
    NewPage,
    SubmitNew,
    EditPage,
    SavePage,
    AskBin,
    Bin,
    Dismiss,
}
