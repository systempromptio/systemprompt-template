//! What the Brain page draws: its facts, the open fact and the page state.

pub use crate::frame::work::Place;
use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_components::graph::GraphState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::theme::rune::TextEdit;

pub use super::model_forms::{
    FactFieldKind, FactForm, FieldInput, FieldsForm, KindField, KindInfo, TopicInfo,
};
pub use super::model_graph::{
    GraphPanel, GraphPicker, SubjectGraph, SubjectLink, SubjectNode, SubjectOpen,
};
pub use super::model_rows::{
    FactBody, FactOrigin, FactState, FilterChip, MemoryProposal, ProposalQueue, Recorder,
    TimelineLine,
};
pub use super::model_tabs::{
    BLOAT_ANALYSIS, BrainOverview, BrainTab, Dispute, DisputeReason, KindHealth, ProposalEffect,
    Recall, RecallAudience, RecallDay, RecallFact, RecallOpen, RecallOutcome, Replay,
    ReplaySummary, Resolution, Resolving, WhyBody, Withheld, WithheldCount,
};
use crate::drive::When;
use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow {
    pub id: RowRef,
    pub statement: String,
    pub kind: String,
    pub kind_name: String,
    pub subject: String,
    pub source: String,
    pub status: FactState,
    pub pinned: bool,
    pub when: When,
    pub topics: Vec<String>,
    pub source_key: Option<String>,
    pub can_confirm: bool,
    pub can_remove: bool,
    pub can_govern: bool,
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
    Erase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrainLayout {
    Cards,
    #[default]
    List,
    Graph,
}

impl BrainLayout {
    pub const LISTED: [Self; 2] = [Self::List, Self::Cards];
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FactActs {
    pub row: Option<FactRow>,
    pub acting: Option<FactAction>,
    pub refused: Option<BrainFailure>,
    pub removing: bool,
    pub disputing: bool,
    pub can_erase: bool,
    pub can_edit: bool,
    pub erasing: bool,
    pub editing: Option<FieldsForm>,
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
    pub kind_list: Vec<KindInfo>,
    pub topics: Vec<TopicInfo>,
    pub topic: Option<String>,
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
    pub subjects: GraphPanel,
    pub find: TextEdit,
    pub overview: Load<BrainOverview>,
    pub recalls: Load<Vec<RecallDay>>,
    pub recalls_more: bool,
    pub audience: RecallAudience,
    pub open_recall: Option<(RowRef, Load<RecallOpen>)>,
    pub disputes: Load<Vec<Dispute>>,
    pub resolving: Option<Resolving>,
    pub replay: Option<Replay>,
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
        let disputes = match (&self.disputes, &self.overview) {
            (Load::Ready(disputes), _) => disputes.len(),
            (_, Load::Ready(view)) => usize::try_from(view.disputed).unwrap_or(usize::MAX),
            _ => 0,
        };
        let proposals = if self.admin {
            self.queue.open_count()
        } else {
            0
        };
        disputes + self.due().len() + proposals
    }

    #[must_use]
    pub fn kind_name<'a>(&'a self, kind: &'a str) -> &'a str {
        self.kind_list
            .iter()
            .find(|k| k.id == kind)
            .map(|k| k.name.as_str())
            .or_else(|| {
                self.facts
                    .ready()?
                    .iter()
                    .find(|f| f.kind == kind)
                    .map(|f| f.kind_name.as_str())
            })
            .unwrap_or(kind)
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
            kind_list: Vec::new(),
            topics: Vec::new(),
            topic: None,
            searching: false,
            more: false,
            selected: None,
            queue: ProposalQueue::default(),
            open: None,
            invalid_search: None,
            locale: Locale::En,
            place: Place::Pane,
            tab: BrainTab::Facts,
            layout: BrainLayout::List,
            acting: None,
            refused: None,
            removing: None,
            disputing: None,
            graph: GraphState::default(),
            subjects: GraphPanel::default(),
            find: TextEdit::default(),
            overview: Load::Idle,
            recalls: Load::Idle,
            recalls_more: false,
            audience: RecallAudience::Mine,
            open_recall: None,
            disputes: Load::Idle,
            resolving: None,
            replay: None,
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
