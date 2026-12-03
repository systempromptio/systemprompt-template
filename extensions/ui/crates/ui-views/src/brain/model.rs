//! What the Brain page draws: its facts, the open fact and the page state.

pub use crate::frame::work::Place;
use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_components::graph::GraphState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;

pub use super::model_rows::{FactState, MemoryProposal, ProposalQueue};
pub use super::model_tabs::{
    BLOAT_ANALYSIS, BrainOverview, BrainTab, CoreRead, Dispute, DisputeReason, FactForm,
    KindHealth, ProposalEffect, Recall, RecallAudience, RecallDay, RecallFact, WhyBody, Withheld,
    WithheldFact,
};
use crate::drive::When;
use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow {
    pub id: RowRef,
    pub statement: String,
    pub kind: String,
    pub subject: String,
    pub source: String,
    pub status: FactState,
    pub pinned: bool,
    pub when: When,
    pub topics: Vec<String>,
    pub source_key: Option<String>,
    pub can_confirm: bool,
    pub can_remove: bool,
    pub review: Option<When>,
}

impl FactRow {
    #[must_use]
    pub const fn can_dispute(&self) -> bool {
        self.status.is_live() && !matches!(self.status, FactState::Disputed)
    }

    #[must_use]
    pub const fn needs_review(&self) -> bool {
        self.status.is_live() && (self.review.is_some() || matches!(self.status, FactState::Stale))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactAction {
    Confirm,
    Retract,
    Pin,
    Unpin,
    Dispute(DisputeReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrainLayout {
    #[default]
    Cards,
    List,
    Graph,
}

impl BrainLayout {
    pub const LISTED: [Self; 2] = [Self::List, Self::Cards];
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterChip {
    pub id: RowRef,
    pub label: String,
    pub on: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineLine {
    pub id: RowRef,
    pub change: String,
    pub by: String,
    pub when: When,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactBody {
    pub statement: String,
    pub source: String,
    pub when: When,
    pub fields: Vec<(String, String)>,
    pub timeline: Vec<TimelineLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FactActs {
    pub row: Option<FactRow>,
    pub acting: Option<FactAction>,
    pub refused: Option<BrainFailure>,
    pub removing: bool,
    pub disputing: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FactOpen {
    pub id: RowRef,
    pub title: String,
    pub body: Load<FactBody>,
    pub locale: Locale,
    pub why: Load<WhyBody>,
    pub acts: FactActs,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BrainLink {
    #[default]
    Online,
    Offline {
        saved: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrainPage {
    pub availability: Availability,
    pub link: BrainLink,
    pub facts: Load<Vec<FactRow>>,
    pub filters: Vec<FilterChip>,
    pub kinds: Pick,
    pub searching: bool,
    pub more: bool,
    pub selected: Option<RowRef>,
    pub queue: ProposalQueue,
    pub open: Option<FactOpen>,
    pub invalid_search: Option<String>,
    pub locale: Locale,
    pub place: Place,
    pub tab: BrainTab,
    pub layout: BrainLayout,
    pub acting: Option<(RowRef, FactAction)>,
    pub refused: Option<(RowRef, FactAction, BrainFailure)>,
    pub removing: Option<RowRef>,
    pub disputing: Option<RowRef>,
    pub graph: GraphState,
    pub overview: BrainOverview,
    pub recalls: CoreRead<Vec<RecallDay>>,
    pub audience: RecallAudience,
    pub open_recall: Option<RowRef>,
    pub disputes: CoreRead<Vec<Dispute>>,
    pub opened: Vec<Dispute>,
    pub form: Option<FactForm>,
    pub admin: bool,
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

    #[must_use]
    pub fn due(&self) -> Vec<&FactRow> {
        self.facts
            .ready()
            .map(|facts| facts.iter().filter(|f| f.needs_review()).collect())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn review_count(&self) -> usize {
        let listed = match &self.disputes {
            CoreRead::Read(Load::Ready(disputes)) => disputes.len(),
            _ => self.opened.len(),
        };
        listed + self.due().len() + self.queue.open_count()
    }
}

impl Default for BrainPage {
    fn default() -> Self {
        Self {
            availability: Availability::Checking,
            link: BrainLink::Online,
            facts: Load::Loading,
            filters: Vec::new(),
            kinds: Pick::All,
            searching: false,
            more: false,
            selected: None,
            queue: ProposalQueue::default(),
            open: None,
            invalid_search: None,
            locale: Locale::En,
            place: Place::Pane,
            tab: BrainTab::Facts,
            layout: BrainLayout::Cards,
            acting: None,
            refused: None,
            removing: None,
            disputing: None,
            graph: GraphState::default(),
            overview: BrainOverview::default(),
            recalls: CoreRead::NotAvailable,
            audience: RecallAudience::Mine,
            open_recall: None,
            disputes: CoreRead::NotAvailable,
            opened: Vec::new(),
            form: None,
            admin: false,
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
