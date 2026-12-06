//! The Brain page: team memory as five tabs, and the intents its presses send.

mod activity;
mod bindings;
mod cards;
pub mod compact;
mod detail;
mod detail_acts;
mod detail_edit;
mod detail_fields;
mod detail_why;
mod disputes;
mod facts;
mod fields;
pub mod fixtures;
mod form;
mod graph;
mod graph_bar;
mod graph_choices;
mod graph_controls;
mod graph_side;
mod model;
mod model_forms;
mod model_graph;
mod model_rows;
mod model_tabs;
mod overview;
mod overview_kinds;
mod page;
mod proposals;
mod reads;
mod recall;
mod review;
mod strings;
mod taxonomy;
mod toolbar;

pub use bindings::{ACCEPT_KEY, REJECT_KEY, brain_bindings, brain_bindings_in};
pub use cards::CARDS_KEY;
pub use detail::{FACT_HEADING_KEY, fact_detail};
pub use facts::{FACTS_KEY, fact_key};
pub use graph::{BRAIN_GRAPH_KEY, graph_model};
pub use model::{
    BLOAT_ANALYSIS, BrainLayout, BrainLink, BrainOverview, BrainPage, BrainTab, Dispute,
    DisputeReason, FactAction, FactActs, FactBody, FactFieldKind, FactForm, FactOpen, FactOrigin,
    FactRow, FactState, FieldInput, FieldsForm, FilterChip, GraphPanel, GraphPicker, KindField,
    KindHealth, KindInfo, MemoryProposal, Place, ProposalEffect, ProposalQueue, Recall,
    RecallAudience, RecallDay, RecallFact, RecallOpen, RecallOutcome, Recorder, Replay,
    ReplaySummary, Resolution, Resolving, SubjectGraph, SubjectLink, SubjectNode, SubjectOpen,
    TimelineLine, TopicInfo, WhyBody, Withheld, WithheldCount,
};
pub use page::{BRAIN_KEY, TABS_KEY, brain_page, tab_key};
pub use proposals::{DECIDE_HAPTIC, QUEUE_KEY, proposal_key, settled_haptic};
pub use strings::origin as origin_words;

use systemprompt_ui_components::graph::{FocusDepth, GraphIntent, GraphState, LayoutKind};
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
    MoreRecalls,
    Topic(RowRef),
    GraphKind(RowRef),
    GraphTopic(RowRef),
    GraphDepth(FocusDepth),
    GraphLayout(LayoutKind),
    GraphFind,
    GraphFit,
    GraphPick(Option<GraphPicker>),
    CloseSubject,
    AskResolve(RowRef),
    Resolve(Resolution),
    CancelResolve,
    Replay(RowRef),
    CloseReplay,
    AskErase(RowRef),
    Erase(RowRef),
    EditFields(RowRef),
    SaveFields,
    CancelEdit,
    FormFlag(RowRef),
    EditFlag(RowRef),
    OpenKnowledge,
}

impl BrainIntent {
    #[must_use]
    pub const fn dispute(id: RowRef) -> Self {
        Self::Dispute(id, DisputeReason::Wrong)
    }
}

pub type Dispatch<S> = fn(&mut S, BrainIntent);

type Lens<S> = for<'a> fn(&'a mut S) -> &'a mut TextEdit;
type Slot<S> = for<'a> fn(&'a mut S, usize) -> &'a mut TextEdit;

#[derive(Debug)]
pub struct BrainHost<S> {
    pub search: Lens<S>,
    pub graph: fn(&mut S) -> &mut GraphState,
    pub send: Dispatch<S>,
    pub subject: Lens<S>,
    pub field: Slot<S>,
    pub edit_field: Slot<S>,
    pub note: Lens<S>,
    pub find: Lens<S>,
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

#[cfg(test)]
#[path = "wired_tests.rs"]
mod wired_tests;

#[cfg(test)]
#[path = "wired_more_tests.rs"]
mod wired_more_tests;

#[cfg(test)]
#[path = "graph_tests.rs"]
mod graph_tests;

#[cfg(test)]
#[path = "detail_tests.rs"]
mod detail_tests;
