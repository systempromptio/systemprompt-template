//! The knowledge base's search, as `DynWork`'s Brain search draws it.
//!
//! The field (Enter searches, Ask writes an answer), the filters by space
//! and language, the results with their snippets and marked words, the
//! answer card whose citations open their documents, and the refusal when
//! nothing is found; loading, offline, refused and failed. The arrows walk
//! the results and Enter opens one. A press never searches here; it hands
//! the host a [`DocSearchIntent`].

mod answer;
mod bindings;
mod filters;
mod hits;
mod model;
mod view;

pub use answer::ANSWER_KEY;
pub use bindings::doc_search_bindings;
pub use hits::hit_key;
pub use model::{
    DocAnswer, DocCitation, DocFilters, DocHit, DocResults, DocSearch, HitSnippet, SpaceFilter,
};
pub use view::{DOC_SEARCH_KEY, knowledge_search};

use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key in the search asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocSearchIntent {
    Search,
    Ask,
    Clear,
    Open(RowRef),
    FocusNext,
    FocusPrevious,
    ToggleFilters,
    ToggleSpace(RowRef),
    AllSpaces,
    PickLanguage(RowRef),
    AnyLanguage,
    Retry,
}

/// How the search hands an intent to the host's state.
pub type SearchSend<S> = fn(&mut S, DocSearchIntent);

/// The host's intent handler and its lens onto the query field.
#[derive(Debug)]
pub struct DocSearchHost<S> {
    pub send: SearchSend<S>,
    pub query: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for DocSearchHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for DocSearchHost<S> {}
