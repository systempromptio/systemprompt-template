//! The Brain as a destination: its state, effects, events and its sidebar
//! entry.

use std::collections::BTreeMap;

use chrono::Utc;
use systemprompt_device_members::brain::{BrainFeed, BrainStatus};
use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, FactDetail, FactListing, Load, ProposalInbox,
};
use systemprompt_identifiers::{BrainFactId, BrainProposalId, BrainRecallId, UserId};
use systemprompt_models::brain::client::FactPage;
use systemprompt_models::brain::views::{
    BrainGraph, BrainOverview, DisputeView, FactView, FactViewPage, KindView, RecallDetail,
    RecallSummary, TopicView,
};
use systemprompt_models::brain::{BrainFact, ProposalReplayReport, SubjectKey};
use systemprompt_ui_screens::build::destinations::{DestinationAdmission, ExtensionDestination};
use systemprompt_ui_views::brain::{
    BrainLayout, BrainTab, FactAction, FactForm, FieldsForm, GraphPanel, RecallAudience, Resolving,
    WhyBody,
};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Destination, availability_reason_in};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
pub use super::brain_intents::{intent, read, run, show_fact};
pub use super::brain_palette::{palette_entries, run_palette};
pub use super::brain_parts::part_keys;
pub use super::brain_slots::BRAIN_HOST;
pub use super::brain_wire::{BrainEffect, BrainEvent};

pub const ID: &str = "brain";
pub(super) const LABEL: &str = "Brain";

#[derive(Debug, Clone)]
pub struct SearchState {
    pub generation: u64,
    pub hits: Load<Vec<BrainFact>>,
}

#[derive(Debug, Clone)]
pub struct SubjectFacts {
    pub subject: SubjectKey,
    pub label: String,
    pub facts: Load<Vec<BrainFact>>,
}

#[derive(Debug, Clone, Default)]
pub struct BrainReads {
    pub overview: Load<BrainOverview>,
    pub kinds: Load<Vec<KindView>>,
    pub topics: Load<Vec<TopicView>>,
    pub recalls: Load<Vec<RecallSummary>>,
    pub recalls_next: Option<String>,
    pub recall: Option<(BrainRecallId, Load<RecallDetail>)>,
    pub disputes: Load<Vec<DisputeView>>,
    pub graph: Load<BrainGraph>,
    pub subject: Option<SubjectFacts>,
    pub replay: Option<(BrainProposalId, Load<ProposalReplayReport>)>,
    pub graph_asked: u64,
    pub recalls_asked: u64,
}

#[derive(Debug, Clone)]
// Why: lint-ok: core-duplicate the desktop window's brain destination state, not the client one
pub struct BrainState {
    pub feed: BrainFeed,
    pub listing: FactListing,
    pub inbox: ProposalInbox,
    pub detail: Option<FactDetail>,
    pub search: TextEdit,
    pub searched: Option<SearchState>,
    pub decided: Option<RowRef>,
    pub invalid_search: Option<String>,
    pub layout: BrainLayout,
    pub graph: GraphState,
    pub panel: GraphPanel,
    pub find: TextEdit,
    pub acting: Option<(BrainFactId, FactAction)>,
    pub refused: Option<(BrainFactId, FactAction, BrainFailure)>,
    pub removing: Option<RowRef>,
    pub erasing: Option<RowRef>,
    pub editing: Option<BrainFactId>,
    pub edit_form: FieldsForm,
    pub tab: BrainTab,
    pub kinds: Pick,
    pub topic: Option<String>,
    pub disputing: Option<RowRef>,
    pub why: Load<WhyBody>,
    pub form: Option<FactForm>,
    pub audience: RecallAudience,
    pub resolving: Option<Resolving>,
    pub reads: BrainReads,
    pub me: Option<UserId>,
    pub governs: BTreeMap<BrainFactId, bool>,
    pub knowledge: Option<systemprompt_ui_views::drive::knowledge::KnowledgeStore>,
    pub people: BTreeMap<String, String>,
}

pub(super) fn row<T: AsRef<str>>(id: T) -> RowRef {
    RowRef(id.as_ref().to_owned())
}

pub(in super::super) fn fact_id(at: &RowRef) -> Option<BrainFactId> {
    BrainFactId::try_new(at.0.clone()).ok()
}

impl BrainState {
    #[must_use]
    pub const fn availability(&self, admitted: bool) -> Availability {
        if !admitted {
            return Availability::Withheld;
        }
        match self.feed.status {
            BrainStatus::Detached => Availability::Detached,
            BrainStatus::Checking => Availability::Checking,
            BrainStatus::Disabled => Availability::Disabled,
            BrainStatus::Enabled => Availability::Ready,
        }
    }

    #[must_use]
    pub fn admin(&self) -> bool {
        self.reads.overview.ready().is_some_and(|o| o.is_admin)
    }

    #[must_use]
    pub fn can_govern(&self, id: &BrainFactId) -> bool {
        self.governs.get(id).copied().unwrap_or_default()
    }

    pub fn heard(&mut self, view: FactView) -> BrainFact {
        self.governs.insert(view.fact.id.clone(), view.can_govern);
        view.fact
    }

    pub fn heard_page(&mut self, page: FactViewPage) -> FactPage {
        FactPage {
            facts: page.facts.into_iter().map(|v| self.heard(v)).collect(),
            next: page.next,
        }
    }

    pub(in super::super) fn known_fact(&self, id: &BrainFactId) -> Option<&BrainFact> {
        let searched = self
            .searched
            .as_ref()
            .and_then(|s| s.hits.ready())
            .into_iter()
            .flatten();
        let subject = self
            .reads
            .subject
            .as_ref()
            .and_then(|s| s.facts.ready())
            .into_iter()
            .flatten();
        let detail = self
            .detail
            .as_ref()
            .and_then(|d| d.fact.ready())
            .into_iter();
        self.listing
            .facts
            .ready()
            .into_iter()
            .flatten()
            .chain(searched)
            .chain(subject)
            .chain(detail)
            .find(|f| f.id == *id)
    }

    pub fn proposal_id(&self, at: &RowRef) -> Option<BrainProposalId> {
        self.inbox
            .open()
            .find(|p| p.id.as_str() == at.0)
            .map(|p| p.id.clone())
    }
}

#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if !admitted(app) {
        return None;
    }
    let open = u64::try_from(app.brain.review_count(Utc::now())).unwrap_or(u64::MAX);
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &glyphs::SPARKLE,
        count: (open > 0).then_some(open),
        selected: is_open(app),
        unavailable: availability_reason_in(app.brain.availability(true), app.locale),
    })
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    app.admissions.model().entries.iter().any(|e| {
        e.destination == ExtensionDestination::Brain
            && e.admission == DestinationAdmission::Admitted
    })
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Brain)
}
