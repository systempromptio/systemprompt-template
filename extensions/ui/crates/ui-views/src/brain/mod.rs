//! The Brain as a page in the main area:
//!
//! whether it can be used here, the review queue of memory proposals with
//! one-key decisions drawn in flight and rolled back visibly on refusal, and
//! the facts with search and filters.
//!
//! An open fact shows in the inspector (Wide), an overlay (Regular) or a pushed
//! page (Compact).
//!
//! In the centre the facts are cards, each confirmed, pinned or removed
//! where it stands, or a graph of the facts around their subjects and topics.
//!
//! The host owns a [`BrainPage`] and lends the view a [`BrainHost`]. A press
//! never changes the Brain here; it hands the host a [`BrainIntent`], and a
//! decision also plays its haptic.

mod bindings;
mod cards;
mod detail;
mod facts;
mod graph;
mod model;
mod page;
mod proposals;
mod strings;

pub use bindings::{ACCEPT_KEY, REJECT_KEY, brain_bindings, brain_bindings_in};
pub use cards::CARDS_KEY;
pub use detail::{FACT_HEADING_KEY, fact_detail};
pub use facts::{FACTS_KEY, fact_key};
pub use graph::{BRAIN_GRAPH_KEY, graph_model};
pub use model::{
    BrainLayout, BrainLink, BrainPage, FactAction, FactBody, FactOpen, FactOrigin, FactRow,
    FilterChip, MemoryProposal, Place, ProposalQueue, TimelineLine,
};
pub use page::{BRAIN_KEY, brain_page};
pub use proposals::{DECIDE_HAPTIC, QUEUE_KEY, proposal_key, settled_haptic};
pub use strings::origin as origin_words;

use systemprompt_ui_components::graph::{GraphIntent, GraphState};
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What a press or a key on the Brain page asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainIntent {
    OpenFact(RowRef),
    CloseFact,
    Accept(RowRef),
    Reject(RowRef),
    Confirm(RowRef),
    TogglePin(RowRef),
    AskRemove(RowRef),
    KeepFact,
    Remove(RowRef),
    Show(BrainLayout),
    Graph(GraphIntent),
    ToggleFilter(RowRef),
    ClearFilters,
    Search,
    LoadMore,
    RetryLoad,
    OpenInstance,
    AskForAccess,
}

/// How a Brain view hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, BrainIntent);

/// The host's lens onto its search text and the graph's own pan, zoom and
/// selection, and its intent handler.
#[derive(Debug)]
pub struct BrainHost<S> {
    pub search: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
    pub graph: fn(&mut S) -> &mut GraphState,
    pub send: Dispatch<S>,
}

impl<S> Clone for BrainHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for BrainHost<S> {}

#[cfg(test)]
#[path = "locale_tests.rs"]
mod locale_tests;

#[cfg(test)]
#[path = "centre_tests.rs"]
mod centre_tests;
