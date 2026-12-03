//! What the Overview, Activity and Review tabs and the Add a fact form draw.

use std::collections::BTreeMap;

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{FactRow, FactState};
use crate::drive::When;
use crate::transcript::RowRef;

pub const BLOAT_ANALYSIS: &str = "bloat";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrainTab {
    Overview,
    #[default]
    Facts,
    Graph,
    Activity,
    Review,
}

impl BrainTab {
    pub const ALL: [Self; 5] = [
        Self::Overview,
        Self::Facts,
        Self::Graph,
        Self::Activity,
        Self::Review,
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub enum CoreRead<T> {
    NotAvailable,
    Read(Load<T>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalEffect {
    ConfigDiff,
    FactActions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisputeReason {
    #[default]
    Wrong,
    Outdated,
    NotOurs,
}

impl DisputeReason {
    pub const ALL: [Self; 3] = [Self::Wrong, Self::Outdated, Self::NotOurs];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Withheld {
    Scope,
    Source,
    AgentCapped,
    Stale,
    ReviewDue,
    Disputed,
    Quota,
    MaxFacts,
    Budget,
    LowScore,
    ContextCap,
    UnknownName,
    NoSignal,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WhyBody {
    pub withheld: Option<Withheld>,
    pub terms: [f64; 6],
}

#[derive(Debug, Clone, PartialEq)]
pub struct KindHealth {
    pub kind: String,
    pub facts: usize,
    pub recalled: Option<u64>,
    pub cited: Option<f64>,
    pub corrected: Option<f64>,
    pub review_due: usize,
    pub never_recalled: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrainOverview {
    pub live: usize,
    pub used: Option<usize>,
    pub awaiting: usize,
    pub disputed: usize,
    pub kinds: Vec<KindHealth>,
}

impl BrainOverview {
    #[must_use]
    pub fn from_facts(facts: &[FactRow], awaiting: usize, never: &[String]) -> Self {
        let mut kinds: BTreeMap<&str, KindHealth> = BTreeMap::new();
        for fact in facts.iter().filter(|f| f.status.is_live()) {
            let health = kinds
                .entry(fact.kind.as_str())
                .or_insert_with(|| KindHealth {
                    kind: fact.kind.clone(),
                    facts: 0,
                    recalled: None,
                    cited: None,
                    corrected: None,
                    review_due: 0,
                    never_recalled: never.contains(&fact.kind),
                });
            health.facts += 1;
            if fact.needs_review() {
                health.review_due += 1;
            }
        }
        Self {
            live: facts.iter().filter(|f| f.status.is_live()).count(),
            used: None,
            awaiting,
            disputed: facts
                .iter()
                .filter(|f| f.status == FactState::Disputed)
                .count(),
            kinds: kinds.into_values().collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RecallAudience {
    #[default]
    Mine,
    Everyone,
}

impl RecallAudience {
    pub const ALL: [Self; 2] = [Self::Mine, Self::Everyone];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallFact {
    pub id: RowRef,
    pub statement: String,
    pub cited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithheldFact {
    pub id: RowRef,
    pub statement: String,
    pub reason: Withheld,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recall {
    pub id: RowRef,
    pub when: When,
    pub client: String,
    pub session: String,
    pub injected: Vec<RecallFact>,
    pub withheld: Vec<WithheldFact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallDay {
    pub day: String,
    pub recalls: Vec<Recall>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispute {
    pub id: RowRef,
    pub fact: RowRef,
    pub statement: String,
    pub reason: DisputeReason,
    pub when: When,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FactForm {
    pub kinds: Vec<String>,
    pub kind: Option<String>,
    pub subject: TextEdit,
    pub statement: TextEdit,
    pub sending: bool,
    pub refused: Option<BrainFailure>,
    pub invalid: Option<String>,
}
