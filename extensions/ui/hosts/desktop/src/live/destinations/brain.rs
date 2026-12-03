//! The Brain as a destination: its state, effects, events and the page model.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, FactDetail, FactFilter, FactListing, Load, ProposalInbox,
};
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, ExtensionDestination,
};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_identifiers::{BrainDisputeId, BrainFactId, BrainProposalId};
use systemprompt_models::brain::client::{FactPage, FactWhy};
use systemprompt_models::brain::{BrainFact, BrainProposal, EnteredFact, FactRevision, FactStatus};
use systemprompt_ui_views::brain::{
    BrainLayout, BrainLink, BrainOverview, BrainPage, BrainTab, CoreRead, Dispute, DisputeReason,
    FactAction, FactActs, FactForm, FactOpen, FilterChip, Place, ProposalQueue, RecallAudience,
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
pub use super::brain_form::{form_statement, form_subject};
pub use super::brain_intents::{intent, read, run, show_fact};
use super::brain_review::{never_recalled, recalls};
use super::brain_rows::{body, card, fact_row, map_load};

pub const ID: &str = "brain";
const LABEL: &str = "Brain";
#[derive(Debug, Clone)]
pub enum BrainEffect {
    Facts {
        generation: u64,
        filter: FactFilter,
        after: Option<String>,
    },
    Proposals,
    Fact(BrainFactId),
    Decide {
        id: BrainProposalId,
        approve: bool,
    },
    Act {
        id: BrainFactId,
        action: FactAction,
    },
    Why(BrainFactId),
    Enter(Box<EnteredFact>),
}
#[derive(Debug, Clone)]
pub enum BrainEvent {
    Feed(BrainFeed),
    Facts {
        generation: u64,
        result: Result<FactPage, BrainFailure>,
    },
    Proposals(Result<Vec<BrainProposal>, BrainFailure>),
    Fact {
        id: BrainFactId,
        fact: Box<Result<BrainFact, BrainFailure>>,
        timeline: Result<Vec<FactRevision>, BrainFailure>,
    },
    Decided {
        id: BrainProposalId,
        result: Result<(), BrainFailure>,
    },
    Acted {
        id: BrainFactId,
        action: FactAction,
        result: Result<(), BrainFailure>,
    },
    Disputed {
        id: BrainFactId,
        reason: DisputeReason,
        result: Result<BrainDisputeId, BrainFailure>,
    },
    Why {
        id: BrainFactId,
        result: Box<Result<FactWhy, BrainFailure>>,
    },
    Entered(Result<(), BrainFailure>),
}
#[derive(Debug, Clone)]
pub struct BrainState {
    pub feed: BrainFeed,
    pub listing: FactListing,
    pub inbox: ProposalInbox,
    pub detail: Option<FactDetail>,
    pub search: TextEdit,
    pub decided: Option<RowRef>,
    pub invalid_search: Option<String>,
    pub layout: BrainLayout,
    pub graph: GraphState,
    pub acting: Option<(BrainFactId, FactAction)>,
    pub refused: Option<(BrainFactId, FactAction, BrainFailure)>,
    pub removing: Option<RowRef>,
    pub tab: BrainTab,
    pub kinds: Pick,
    pub disputing: Option<RowRef>,
    pub why: Load<WhyBody>,
    pub opened: Vec<Dispute>,
    pub form: Option<FactForm>,
    pub audience: RecallAudience,
    pub open_recall: Option<RowRef>,
}

pub(super) fn row<T: AsRef<str>>(id: T) -> RowRef {
    RowRef(id.as_ref().to_owned())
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

    pub(in super::super) fn fact_id(&self, at: &RowRef) -> Option<BrainFactId> {
        self.listing
            .facts
            .ready()?
            .iter()
            .find(|f| f.id.as_str() == at.0)
            .map(|f| f.id.clone())
    }

    pub fn proposal_id(&self, at: &RowRef) -> Option<BrainProposalId> {
        self.inbox
            .open()
            .find(|p| p.id.as_str() == at.0)
            .map(|p| p.id.clone())
    }

    fn queue(&self, now: DateTime<Utc>) -> ProposalQueue {
        let cards = map_load(&self.inbox.proposals, |_| {
            self.inbox.open().map(|p| card(p, now)).collect()
        });
        ProposalQueue {
            cards,
            pending: self
                .inbox
                .pending
                .as_ref()
                .map(|(id, d)| (row(id.as_str()), *d)),
            outcome: self.decided.clone().zip(self.inbox.outcome),
        }
    }

    fn open_fact(&self, now: DateTime<Utc>) -> Option<FactOpen> {
        let detail = self.detail.as_ref()?;
        let listed = self.listing.fact(&detail.id);
        let title = detail
            .fact
            .ready()
            .or(listed)
            .map_or_else(|| LABEL.to_owned(), |f| f.subject.to_string());
        Some(FactOpen {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            id: row(detail.id.as_str()),
            title,
            body: map_load(&detail.fact, |fact| body(fact, &detail.timeline, now)),
            why: self.why.clone(),
            acts: FactActs {
                row: listed.map(|f| fact_row(f, now)),
                acting: self
                    .acting
                    .as_ref()
                    .filter(|(id, _)| *id == detail.id)
                    .map(|(_, a)| *a),
                refused: self
                    .refused
                    .as_ref()
                    .filter(|(id, ..)| *id == detail.id)
                    .map(|(.., f)| *f),
                removing: self
                    .removing
                    .as_ref()
                    .is_some_and(|r| r.0 == detail.id.as_str()),
                disputing: self
                    .disputing
                    .as_ref()
                    .is_some_and(|r| r.0 == detail.id.as_str()),
            },
        })
    }
    #[must_use]
    pub fn link(&self) -> BrainLink {
        let unreachable =
            |failure: Option<&BrainFailure>| failure == Some(&BrainFailure::Unreachable);
        let facts = match &self.listing.facts {
            Load::Failed(failure) => Some(failure),
            _ => None,
        };
        let proposals = match &self.inbox.proposals {
            Load::Failed(failure) => Some(failure),
            _ => None,
        };
        if unreachable(facts) || unreachable(proposals) {
            BrainLink::Offline { saved: None }
        } else {
            BrainLink::Online
        }
    }

    #[must_use]
    pub fn model(&self, admitted: bool, now: DateTime<Utc>) -> BrainPage {
        let filter = &self.listing.filter;
        let rows: Vec<_> = self
            .listing
            .facts
            .ready()
            .map(|facts| facts.iter().map(|f| fact_row(f, now)).collect())
            .unwrap_or_default();
        let overview =
            BrainOverview::from_facts(&rows, self.review_count(now), &never_recalled(&self.inbox));
        BrainPage {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            availability: self.availability(admitted),
            link: self.link(),
            facts: map_load(&self.listing.facts, |_| rows.clone()),
            kinds: self.kinds.clone(),
            tab: self.tab,
            disputing: self.disputing.clone(),
            overview,
            recalls: recalls(self),
            audience: self.audience,
            open_recall: self.open_recall.clone(),
            disputes: CoreRead::NotAvailable,
            opened: self.opened.clone(),
            form: self.form.clone(),
            admin: false,
            filters: FactStatus::ALL
                .into_iter()
                .map(|s| FilterChip {
                    id: row(s.as_str()),
                    label: s.as_str().to_owned(),
                    on: filter.has_status(s),
                })
                .collect(),
            searching: filter.kind.is_some() || filter.subject.is_some(),
            more: self.listing.next.is_some(),
            selected: self.listing.selected.as_ref().map(|id| row(id.as_str())),
            queue: self.queue(now),
            open: self.open_fact(now),
            invalid_search: self.invalid_search.clone(),
            place: Place::Pane,
            layout: self.layout,
            acting: self
                .acting
                .as_ref()
                .map(|(id, action)| (row(id.as_str()), *action)),
            refused: self
                .refused
                .as_ref()
                .map(|(id, action, failure)| (row(id.as_str()), *action, *failure)),
            removing: self.removing.clone(),
            graph: self.graph.clone(),
        }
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
