//! The Brain page: team memory as five tabs, and the intents its presses send.

mod activity;
mod bindings;
mod cards;
mod detail;
mod detail_acts;
mod facts;
mod form;
mod graph;
mod model;
mod model_rows;
mod model_tabs;
mod overview;
mod page;
mod proposals;
mod review;
mod strings;
mod toolbar;

pub use bindings::{ACCEPT_KEY, REJECT_KEY, brain_bindings, brain_bindings_in};
pub use cards::CARDS_KEY;
pub use detail::{FACT_HEADING_KEY, fact_detail};
pub use facts::{FACTS_KEY, fact_key};
pub use graph::{BRAIN_GRAPH_KEY, graph_model};
pub use model::{
    BLOAT_ANALYSIS, BrainLayout, BrainLink, BrainOverview, BrainPage, BrainTab, CoreRead, Dispute,
    DisputeReason, FactAction, FactActs, FactBody, FactForm, FactOpen, FactOrigin, FactRow,
    FactState, FilterChip, KindHealth, MemoryProposal, Place, ProposalEffect, ProposalQueue,
    Recall, RecallAudience, RecallDay, RecallFact, TimelineLine, WhyBody, Withheld, WithheldFact,
};
pub use page::{BRAIN_KEY, TABS_KEY, brain_page, tab_key};
pub use proposals::{DECIDE_HAPTIC, QUEUE_KEY, proposal_key, settled_haptic};
pub use strings::origin as origin_words;

use systemprompt_ui_components::graph::{GraphIntent, GraphState};
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainIntent {
    Tab(BrainTab),
    OpenFact(RowRef),
    CloseFact,
    Accept(RowRef),
    Reject(RowRef),
    Confirm(RowRef),
    TogglePin(RowRef),
    AskRemove(RowRef),
    KeepFact,
    Remove(RowRef),
    AskDispute(RowRef),
    Dispute(RowRef, DisputeReason),
    Show(BrainLayout),
    Graph(GraphIntent),
    ToggleFilter(RowRef),
    Kinds(Pick),
    OpenKind(RowRef),
    ClearFilters,
    Search,
    LoadMore,
    RetryLoad,
    OpenInstance,
    AddFact,
    FormKind(RowRef),
    SubmitFact,
    CloseForm,
    Audience(RecallAudience),
    OpenRecall(RowRef),
}

impl BrainIntent {
    #[must_use]
    pub const fn dispute(id: RowRef) -> Self {
        Self::Dispute(id, DisputeReason::Wrong)
    }
}

pub type Dispatch<S> = fn(&mut S, BrainIntent);

type Lens<S> = for<'a> fn(&'a mut S) -> &'a mut TextEdit;

#[derive(Debug)]
pub struct BrainHost<S> {
    pub search: Lens<S>,
    pub graph: fn(&mut S) -> &mut GraphState,
    pub send: Dispatch<S>,
    pub subject: Lens<S>,
    pub statement: Lens<S>,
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

#[cfg(test)]
#[path = "tab_tests.rs"]
mod tab_tests;
