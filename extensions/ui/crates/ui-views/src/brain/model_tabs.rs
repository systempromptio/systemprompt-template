//! What the Overview, Activity and Review tabs and the fact forms draw.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::theme::rune::TextEdit;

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
    pub name: String,
    pub facts: u64,
    pub recalled: u64,
    pub cited: Option<f64>,
    pub corrected: Option<f64>,
    pub review_due: u64,
    pub disputes: u64,
}

impl KindHealth {
    #[must_use]
    pub const fn never_recalled(&self) -> bool {
        self.facts > 0 && self.recalled == 0
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrainOverview {
    pub live: u64,
    pub recalled: u64,
    pub recalls: u64,
    pub awaiting: u64,
    pub disputed: u64,
    pub kinds: Vec<KindHealth>,
}

impl BrainOverview {
    #[must_use]
    pub fn never_recalled(&self) -> Vec<&KindHealth> {
        self.kinds.iter().filter(|k| k.never_recalled()).collect()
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallOutcome {
    Cited,
    Corrected,
    Unused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallFact {
    pub id: RowRef,
    pub statement: String,
    pub kind: String,
    pub outcome: RecallOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WithheldCount {
    pub reason: Withheld,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recall {
    pub id: RowRef,
    pub when: When,
    pub client: String,
    pub session: String,
    pub project: Option<String>,
    pub given: u32,
    pub held: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallOpen {
    pub given: Vec<RecallFact>,
    pub withheld: Vec<WithheldCount>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallDay {
    pub day: String,
    pub date: String,
    pub days_ago: i64,
    pub recalls: Vec<Recall>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispute {
    pub id: RowRef,
    pub fact: RowRef,
    pub statement: String,
    pub kind: String,
    pub reason: String,
    pub when: When,
    pub can_resolve: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Upheld,
    Dismissed,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resolving {
    pub id: RowRef,
    pub note: TextEdit,
    pub sending: Option<Resolution>,
    pub refused: Option<BrainFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplaySummary {
    pub events: u64,
    pub create: u64,
    pub revise: u64,
    pub dispute: u64,
    pub unchanged: u64,
    pub failed: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Replay {
    pub id: RowRef,
    pub report: Load<ReplaySummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactFieldKind {
    Text,
    Entity,
    Date,
    Number,
    Bool,
    Choice,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindField {
    pub name: String,
    pub label: String,
    pub kind: FactFieldKind,
    pub required: bool,
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindInfo {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub fields: Vec<KindField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldInput {
    pub name: String,
    pub label: String,
    pub kind: Option<FactFieldKind>,
    pub required: bool,
    pub fixed: bool,
    pub edit: TextEdit,
    pub flag: bool,
}

impl FieldInput {
    #[must_use]
    pub fn of(field: &KindField, text: &str) -> Self {
        Self {
            name: field.name.clone(),
            label: field.label.clone(),
            kind: Some(field.kind),
            required: field.required,
            fixed: field.fixed,
            edit: TextEdit::new(text),
            flag: matches!(text, "true" | "yes"),
        }
    }

    #[must_use]
    pub fn filled(&self) -> bool {
        self.kind == Some(FactFieldKind::Bool) || !self.edit.text.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FieldsForm {
    pub fields: Vec<FieldInput>,
    pub sending: bool,
    pub refused: Option<BrainFailure>,
    pub invalid: Option<String>,
}

impl FieldsForm {
    #[must_use]
    pub fn ready(&self) -> bool {
        !self.sending && self.fields.iter().all(|f| !f.required || f.filled())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FactForm {
    pub kinds: Vec<KindInfo>,
    pub kind: Option<String>,
    pub subject: TextEdit,
    pub fields: FieldsForm,
}

impl FactForm {
    #[must_use]
    pub fn picked(&self) -> Option<&KindInfo> {
        let kind = self.kind.as_deref()?;
        self.kinds.iter().find(|k| k.id == kind)
    }
}
