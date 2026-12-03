//! Brain as a destination: the facts and the review queue of memory proposals,
//!
//! drawn from the brain extension's service (core attaches the applied
//! instance's brain and probes whether it is enabled), with each decision drawn
//! in flight until the instance answers.
//!
//! Listed in the sidebar once the instance admits the extension, with the open
//! proposals as its count; a Brain the instance does not admit is listed
//! disabled with its reason by [`super::sidebar`]; absent while nothing has
//! said.
//!
//! The listing, the inbox and the open fact are core's screen machines
//! (`FactListing`, `ProposalInbox`, `FactDetail`); this file reduces them
//! to the rows the page draws: as cards or a graph in the centre while the
//! Brain is the section in hand, or as a list in the working pane beside a
//! conversation (`work::view`), with a fact opened from either shown in the
//! pane. A fact confirmed, pinned or removed from its card is drawn in flight
//! until the instance answers, and the facts are read again when it does.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, FactDetail, FactFilter, FactListing, Load, ProposalInbox,
};
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, ExtensionDestination,
};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_identifiers::{BrainFactId, BrainProposalId};
use systemprompt_models::brain::client::FactPage;
use systemprompt_models::brain::{BrainFact, BrainProposal, FactRevision, FactStatus};
use systemprompt_ui_views::brain::{
    BrainLayout, BrainLink, BrainPage, FactAction, FactOpen, FilterChip, Place, ProposalQueue,
};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Destination, availability_reason_in};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
pub use super::brain_intents::{intent, read, run, show_fact};
use super::brain_rows::{body, card, fact_row, map_load};

pub const ID: &str = "brain";
const LABEL: &str = "Brain";

/// What the Brain page asks the service to do.
#[derive(Debug, Clone)]
pub enum BrainEffect {
    // Why: `generation` is the listing's read it answers, so an answer to a
    // superseded read is dropped.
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
}

/// What comes back: the service's feed, and the instance's answer to a
/// read or a decision, reduced to what the person can act on.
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
}

/// The Brain as this window holds it.
#[derive(Debug, Clone, Default)]
pub struct BrainState {
    pub feed: BrainFeed,
    pub listing: FactListing,
    pub inbox: ProposalInbox,
    pub detail: Option<FactDetail>,
    pub search: TextEdit,
    // Why: core's inbox keeps how the last decision ended but not on which
    // proposal; the queue draws the outcome on its card.
    pub decided: Option<RowRef>,
    // Why: why the last search was not taken as a filter, drawn in place
    // under the field until a search is taken or the filters are cleared.
    pub invalid_search: Option<String>,
    // Why: how the centre lays the facts out, and the graph's own pan,
    // zoom and selection, kept while the window lives.
    pub layout: BrainLayout,
    pub graph: GraphState,
    // Why: the change in flight on a fact, the one the instance last
    // refused, and the fact whose card is asking before it is removed.
    pub acting: Option<(BrainFactId, FactAction)>,
    pub refused: Option<(BrainFactId, FactAction, BrainFailure)>,
    pub removing: Option<RowRef>,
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
        })
    }

    // Why: the page is offline while the instance cannot be reached on the
    // last read of the facts or the queue; any other answer means it can.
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
        BrainPage {
            locale: systemprompt_ui_views::components::locale::Locale::En,
            availability: self.availability(admitted),
            link: self.link(),
            facts: map_load(&self.listing.facts, |facts| {
                facts.iter().map(|f| fact_row(f, now)).collect()
            }),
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
            // Why: the instance offers no route to ask for access, so the
            // denial says who to ask and draws no button (N13).
            ask: false,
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

// Why: the sidebar's entry while the instance admits the Brain, with the
// open proposals as its count; one it does not admit is listed disabled by
// the shared sidebar, so this adds nothing then.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if !admitted(app) {
        return None;
    }
    let open = u64::try_from(app.brain.inbox.open_count()).unwrap_or(u64::MAX);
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

// Why: the Brain shows in the working pane, its list or a fact.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Brain)
}
