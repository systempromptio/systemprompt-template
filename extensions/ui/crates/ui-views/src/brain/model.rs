//! What the Brain page draws. Availability, the read's state (`Load` with
//! `BrainFailure`) and the decision in flight (`Decision`,
//! `DecisionOutcome`) are core's own screen types. The fact and proposal
//! records (`systemprompt_models::brain`) are not a dependency of this crate,
//! so the host reduces each to the row the page draws, keyed by its id.

pub use crate::frame::work::Place;
use systemprompt_screens::brain::{Availability, BrainFailure, Decision, DecisionOutcome, Load};
use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_components::graph::GraphState;
use systemprompt_ui_components::locale::Locale;

use crate::drive::When;
use crate::transcript::RowRef;

/// One fact in the list: what it says, its kind and subject, where it came
/// from and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow {
    pub id: RowRef,
    pub statement: String,
    pub kind: String,
    pub subject: String,
    pub source: String,
    pub status: String,
    pub pinned: bool,
    pub when: When,
    // Why: what ties this fact to others in the graph: the topics it is
    // filed under and the one document, session or run it was drawn from.
    pub topics: Vec<String>,
    pub source_key: Option<String>,
    // Why: a fact already confirmed offers no Confirm, and one retired or
    // superseded offers nothing: the instance would refuse both.
    pub can_confirm: bool,
    pub can_remove: bool,
}

/// What a person can do to one fact from its card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactAction {
    Confirm,
    Retract,
    Pin,
    Unpin,
}

/// How the centre lays the facts out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrainLayout {
    #[default]
    Cards,
    Graph,
}

impl BrainLayout {
    pub const ALL: [Self; 2] = [Self::Cards, Self::Graph];
}

/// Where a fact came from, as its row names it: the class of its source
/// without the ids, which the detail keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactOrigin {
    Entered,
    Session,
    Document,
    Comment,
    Run,
    Aggregate,
    External(String),
}

/// A filter the list can be narrowed by (a status, a kind), on or off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterChip {
    pub id: RowRef,
    pub label: String,
    pub on: bool,
}

/// One revision in a fact's timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineLine {
    pub id: RowRef,
    pub change: String,
    pub by: String,
    pub when: When,
}

/// The open fact as the detail shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactBody {
    pub statement: String,
    pub source: String,
    pub when: When,
    pub fields: Vec<(String, String)>,
    pub timeline: Vec<TimelineLine>,
}

/// The open fact: its id and its read.
#[derive(Debug, Clone, PartialEq)]
pub struct FactOpen {
    pub id: RowRef,
    pub title: String,
    pub body: Load<FactBody>,
    pub locale: Locale,
}

/// One memory proposal: what will be remembered, what kind of change it
/// is, and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryProposal {
    pub id: RowRef,
    pub remember: String,
    pub kind: String,
    pub source: String,
    pub when: When,
}

/// The review queue, in the shape of core's `ProposalInbox`: the open
/// proposals, the decision in flight and how the last one ended.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProposalQueue {
    pub cards: Load<Vec<MemoryProposal>>,
    pub pending: Option<(RowRef, Decision)>,
    pub outcome: Option<(RowRef, DecisionOutcome)>,
}

impl ProposalQueue {
    #[must_use]
    pub fn open_count(&self) -> usize {
        self.cards.ready().map_or(0, Vec::len)
    }

    #[must_use]
    pub fn pending_on(&self, id: &RowRef) -> Option<Decision> {
        self.pending
            .as_ref()
            .filter(|(p, _)| p == id)
            .map(|(_, d)| *d)
    }

    #[must_use]
    pub fn refused_on(&self, id: &RowRef) -> Option<(Decision, BrainFailure)> {
        match &self.outcome {
            Some((p, DecisionOutcome::Failed(decision, failure))) if p == id => {
                Some((*decision, *failure))
            },
            _ => None,
        }
    }
}

/// Whether the page reads live, or shows what was saved while offline.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BrainLink {
    #[default]
    Online,
    Offline {
        saved: Option<String>,
    },
}

/// Everything the Brain page draws.
#[derive(Debug, Clone, PartialEq)]
pub struct BrainPage {
    pub availability: Availability,
    pub link: BrainLink,
    pub facts: Load<Vec<FactRow>>,
    pub filters: Vec<FilterChip>,
    pub searching: bool,
    pub more: bool,
    pub selected: Option<RowRef>,
    pub queue: ProposalQueue,
    pub open: Option<FactOpen>,
    // Why: why the last search was not taken as a filter, drawn under the
    // field; `None` while the search stands.
    pub invalid_search: Option<String>,
    // Why: Ask for access is drawn only where the host can send the ask.
    pub ask: bool,
    pub locale: Locale,
    pub place: Place,
    pub layout: BrainLayout,
    // Why: the change in flight on a fact, drawn on its card until the
    // instance answers, and the one it last refused, drawn there with why.
    pub acting: Option<(RowRef, FactAction)>,
    pub refused: Option<(RowRef, FactAction, BrainFailure)>,
    // Why: Remove is asked twice, since a retired fact does not come back;
    // this is the fact whose card is asking.
    pub removing: Option<RowRef>,
    pub graph: GraphState,
}

impl BrainPage {
    #[must_use]
    pub fn acting_on(&self, id: &RowRef) -> Option<FactAction> {
        self.acting
            .as_ref()
            .filter(|(at, _)| at == id)
            .map(|(_, action)| *action)
    }

    #[must_use]
    pub fn refused_on(&self, id: &RowRef) -> Option<BrainFailure> {
        self.refused
            .as_ref()
            .filter(|(at, ..)| at == id)
            .map(|(.., failure)| *failure)
    }
}

impl Default for BrainPage {
    fn default() -> Self {
        Self {
            availability: Availability::Checking,
            link: BrainLink::Online,
            facts: Load::Loading,
            filters: Vec::new(),
            searching: false,
            more: false,
            selected: None,
            queue: ProposalQueue::default(),
            open: None,
            invalid_search: None,
            ask: true,
            locale: Locale::En,
            place: Place::Pane,
            layout: BrainLayout::Cards,
            acting: None,
            refused: None,
            removing: None,
            graph: GraphState::default(),
        }
    }
}

impl ScreenStates for BrainPage {
    const STATES: &'static [ScreenState] = &[
        ScreenState::Loading,
        ScreenState::Empty,
        ScreenState::Partial,
        ScreenState::Error,
        ScreenState::Offline,
        ScreenState::Stale,
        ScreenState::Denied,
        ScreenState::Ready,
    ];

    fn screen_state(&self) -> ScreenState {
        match self.availability {
            Availability::Checking => return ScreenState::Loading,
            Availability::Detached => return ScreenState::Offline,
            Availability::Withheld | Availability::Disabled => return ScreenState::Denied,
            Availability::Ready => {},
        }
        let offline = matches!(self.link, BrainLink::Offline { .. });
        match &self.facts {
            Load::Idle | Load::Loading => ScreenState::Loading,
            Load::Failed(BrainFailure::Forbidden) => ScreenState::Denied,
            Load::Failed(_) if offline => ScreenState::Offline,
            Load::Failed(_) => ScreenState::Error,
            Load::Ready(_) if offline => ScreenState::Stale,
            Load::Ready(facts) if facts.is_empty() && self.queue.open_count() == 0 => {
                ScreenState::Empty
            },
            Load::Ready(_) if self.more => ScreenState::Partial,
            Load::Ready(_) => ScreenState::Ready,
        }
    }
}
