//! Brain as a destination: the facts and the review queue of memory
//! proposals, drawn from the brain extension's service (core attaches the
//! applied instance's brain and probes whether it is enabled), with each
//! decision drawn in flight until the instance answers. Listed in the
//! sidebar once the instance admits the extension, with the open proposals
//! as its count; a Brain the instance does not admit is listed disabled
//! with its reason by [`super::sidebar`]; absent while nothing has said.
//!
//! The listing, the inbox and the open fact are core's screen machines
//! (`FactListing`, `ProposalInbox`, `FactDetail`); this file reduces them
//! to the rows the page draws.

use chrono::{DateTime, Local, Utc};
use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, FactDetail, FactFilter, FactListing, Load, ProposalInbox,
};
use systemprompt_harness::client::screen::destinations::{DestinationAdmission, ExtensionDestination};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_identifiers::{BrainFactId, BrainProposalId};
use systemprompt_models::brain::client::FactPage;
use systemprompt_models::brain::{BrainFact, BrainProposal, FactRevision, FactStatus, ProposalKind};
use systemprompt_ui_views::brain::{
    BrainHost, BrainLink, BrainPage, FactBody, FactOpen, FactRow, FilterChip, ProposalCard,
    ProposalQueue, TimelineLine, brain_page, fact_detail,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::drive::When;
use systemprompt_ui_views::frame::{Destination, SizeClass, availability_reason};
use systemprompt_ui_views::transcript::RowRef;

pub use super::brain_intents::{intent, open, run};
use super::super::{LiveApp, Page};

pub const ID: &str = "brain";
const LABEL: &str = "Brain";
const SYSTEM: &str = "system";

/// What the Brain page asks the service to do.
#[derive(Debug, Clone)]
pub enum BrainEffect {
    // Why: `generation` is the listing's read it answers, so an answer to a
    // superseded read is dropped.
    Facts { generation: u64, filter: FactFilter, after: Option<String> },
    Proposals,
    Fact(BrainFactId),
    Decide { id: BrainProposalId, approve: bool },
}

/// What comes back: the service's feed, and the instance's answer to a
/// read or a decision, reduced to what the person can act on.
#[derive(Debug, Clone)]
pub enum BrainEvent {
    Feed(BrainFeed),
    Facts { generation: u64, result: Result<FactPage, BrainFailure> },
    Proposals(Result<Vec<BrainProposal>, BrainFailure>),
    Fact { id: BrainFactId, fact: Result<BrainFact, BrainFailure>, timeline: Result<Vec<FactRevision>, BrainFailure> },
    Decided { id: BrainProposalId, result: Result<(), BrainFailure> },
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
}

pub(super) fn row<T: AsRef<str>>(id: T) -> RowRef {
    RowRef(id.as_ref().to_owned())
}

fn when(at: DateTime<Utc>, now: DateTime<Utc>) -> When {
    When {
        ago_ms: (now - at).num_milliseconds(),
        absolute: at.with_timezone(&Local).format("%e %b %Y, %H:%M").to_string(),
    }
}

fn map_load<T, U>(load: &Load<T>, f: impl FnOnce(&T) -> U) -> Load<U> {
    match load {
        Load::Idle => Load::Idle,
        Load::Loading => Load::Loading,
        Load::Ready(value) => Load::Ready(f(value)),
        Load::Failed(failure) => Load::Failed(*failure),
    }
}

fn fact_row(fact: &BrainFact, now: DateTime<Utc>) -> FactRow {
    FactRow {
        id: row(fact.id.as_str()),
        statement: fact.statement.clone(),
        kind: fact.kind.as_str().to_owned(),
        subject: fact.subject.to_string(),
        source: fact.source.label(),
        status: fact.status.as_str().to_owned(),
        pinned: fact.pinned,
        when: when(fact.observed_at, now),
    }
}

const fn proposal_kind(kind: ProposalKind) -> &'static str {
    match kind {
        ProposalKind::ConfigDiff => "Configuration change",
        ProposalKind::FactActions => "Fact changes",
    }
}

fn card(proposal: &BrainProposal, now: DateTime<Utc>) -> ProposalCard {
    ProposalCard {
        id: row(proposal.id.as_str()),
        remember: proposal.summary.clone(),
        kind: proposal_kind(proposal.kind).to_owned(),
        source: proposal.analysis.clone(),
        when: when(proposal.created_at, now),
    }
}

// JSON: `BrainFact.fields` is core's open map, shaped by each fact kind's
// own schema; a string is shown as written and anything else as its JSON text.
fn field_text(value: &serde_json::Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

fn body(fact: &BrainFact, timeline: &Load<Vec<FactRevision>>, now: DateTime<Utc>) -> FactBody {
    let mut fields = vec![
        ("Kind".to_owned(), fact.kind.as_str().to_owned()),
        ("Subject".to_owned(), fact.subject.to_string()),
        ("Status".to_owned(), fact.status.as_str().to_owned()),
    ];
    fields.extend(fact.fields.iter().map(|(k, v)| (k.clone(), field_text(v))));
    let timeline = timeline
        .ready()
        .into_iter()
        .flatten()
        .map(|r| TimelineLine {
            id: row(r.id.as_str()),
            change: r.change.as_str().to_owned(),
            by: r.actor.as_ref().map_or_else(|| SYSTEM.to_owned(), ToString::to_string),
            when: when(r.recorded_at, now),
        })
        .collect();
    FactBody {
        statement: fact.statement.clone(),
        source: fact.source.label(),
        when: when(fact.observed_at, now),
        fields,
        timeline,
    }
}

impl BrainState {
    #[must_use]
    pub fn availability(&self, admitted: bool) -> Availability {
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
        self.listing.facts.ready()?.iter().find(|f| f.id.as_str() == at.0).map(|f| f.id.clone())
    }

    pub(in super::super) fn proposal_id(&self, at: &RowRef) -> Option<BrainProposalId> {
        self.inbox.open().find(|p| p.id.as_str() == at.0).map(|p| p.id.clone())
    }

    fn queue(&self, now: DateTime<Utc>) -> ProposalQueue {
        let cards = map_load(&self.inbox.proposals, |_| self.inbox.open().map(|p| card(p, now)).collect());
        ProposalQueue {
            cards,
            pending: self.inbox.pending.as_ref().map(|(id, d)| (row(id.as_str()), *d)),
            outcome: self.decided.clone().zip(self.inbox.outcome),
        }
    }

    fn open_fact(&self, now: DateTime<Utc>) -> Option<FactOpen> {
        let detail = self.detail.as_ref()?;
        let listed = self.listing.fact(&detail.id);
        let title = detail.fact.ready().or(listed).map_or_else(|| LABEL.to_owned(), |f| f.subject.to_string());
        Some(FactOpen {
            id: row(detail.id.as_str()),
            title,
            body: map_load(&detail.fact, |fact| body(fact, &detail.timeline, now)),
        })
    }

    // Why: the page is offline while the instance cannot be reached on the
    // last read of the facts or the queue; any other answer means it can.
    #[must_use]
    pub fn link(&self) -> BrainLink {
        let unreachable = |failure: Option<&BrainFailure>| failure == Some(&BrainFailure::Unreachable);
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
            availability: self.availability(admitted),
            link: self.link(),
            facts: map_load(&self.listing.facts, |facts| facts.iter().map(|f| fact_row(f, now)).collect()),
            filters: FactStatus::ALL
                .into_iter()
                .map(|s| FilterChip { id: row(s.as_str()), label: s.as_str().to_owned(), on: filter.has_status(s) })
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
        unavailable: availability_reason(app.brain.availability(true)),
    })
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    app.admissions
        .model()
        .entries
        .iter()
        .any(|e| e.destination == ExtensionDestination::Brain && e.admission == DestinationAdmission::Admitted)
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

fn search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.search
}

const HOST: BrainHost<LiveApp> = BrainHost { search, send: intent };

// Why: the page, and the open fact: in the inspector at Wide, in place of
// the page (pushed) otherwise.
#[must_use]
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<(El, Option<El>)> {
    if !is_open(app) {
        return None;
    }
    let model = app.brain.model(admitted(app), Utc::now());
    let detail = model.open.as_ref().map(|open| fact_detail(t, open, size, intent));
    match detail {
        Some(detail) if size != SizeClass::Wide => Some((detail, None)),
        detail => Some((brain_page(t, &model, &app.brain.search, HOST, size), detail)),
    }
}
