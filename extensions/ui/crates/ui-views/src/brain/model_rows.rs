//! A fact's state and the review queue's proposals, as the page draws them.

use systemprompt_screens::brain::{BrainFailure, Decision, DecisionOutcome, Load};

use super::model_tabs::{BLOAT_ANALYSIS, ProposalEffect};
use crate::drive::When;
use crate::transcript::RowRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FactState {
    Candidate,
    Proposed,
    Confirmed,
    Disputed,
    Stale,
    Superseded,
    Retired,
}

impl FactState {
    pub const ALL: [Self; 7] = [
        Self::Candidate,
        Self::Proposed,
        Self::Confirmed,
        Self::Disputed,
        Self::Stale,
        Self::Superseded,
        Self::Retired,
    ];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Candidate => "candidate",
            Self::Proposed => "proposed",
            Self::Confirmed => "confirmed",
            Self::Disputed => "disputed",
            Self::Stale => "stale",
            Self::Superseded => "superseded",
            Self::Retired => "retired",
        }
    }

    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    #[must_use]
    pub const fn is_live(self) -> bool {
        !matches!(self, Self::Superseded | Self::Retired)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryProposal {
    pub id: RowRef,
    pub remember: String,
    pub kind: String,
    pub source: String,
    pub when: When,
    pub change: ProposalEffect,
}

impl MemoryProposal {
    #[must_use]
    pub fn is_bloat(&self) -> bool {
        self.source == BLOAT_ANALYSIS
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProposalQueue {
    pub cards: Load<Vec<MemoryProposal>>,
    pub pending: Option<(RowRef, Decision)>,
    pub outcome: Option<(RowRef, DecisionOutcome)>,
}

impl ProposalQueue {
    #[must_use]
    pub fn open_count(&self) -> usize {
        self.decidable().len()
    }

    #[must_use]
    pub fn decidable(&self) -> Vec<&MemoryProposal> {
        self.cards
            .ready()
            .map(|cards| cards.iter().filter(|c| !c.is_bloat()).collect())
            .unwrap_or_default()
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
pub enum Recorder {
    Named(String),
    Teammate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactBody {
    pub statement: String,
    pub source: String,
    pub entered: Option<Recorder>,
    pub when: When,
    pub fields: Vec<(String, String)>,
    pub timeline: Vec<TimelineLine>,
}
