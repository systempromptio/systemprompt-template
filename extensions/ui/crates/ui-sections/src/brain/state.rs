//! The Brain as one window or one phone holds it: the facts last read, why
//! the latest read failed, the fact opened, the proposals, what stands over
//! the page and what was last done or refused.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::draft::DraftProblem;
use super::model::{
    BrainTab, FactAct, FactFilter, FactRow, FactsRead, ProposalRow, ProposalState, Ruling,
    TimelineLine,
};
use super::port::Done;
use super::problem::BrainProblem;
use super::words::BrainSay;
use crate::chrome::PageChrome;
use crate::row::RowRef;

/// Where the read of the facts stands, as a page draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainLoad {
    Loading,
    Ready,
    Empty,
    Failed { cause: String },
    // Why: rows kept after a read that failed, with when they were fresh.
    Stale { since: DateTime<Utc>, cause: String },
    Refused { reason: String },
}

/// The one thing standing over the page: a sheet on a phone, a dialog or a
/// popover on a desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Over {
    Filter,
    Reason(FactAct),
    Enter,
    Edit,
    Erase,
}

/// A change sent and not yet answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Write {
    Enter,
    Edit,
    Erase,
}

/// The fact opened: its row and timeline once read, or why they were not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactOpen {
    pub id: RowRef,
    pub row: Option<FactRow>,
    pub timeline: Option<Vec<TimelineLine>>,
    pub failed: Option<BrainProblem>,
}

/// What the page says about the last press: done, or why not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainNotice {
    Done(Done),
    Refused(BrainProblem),
}

impl BrainNotice {
    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        let key = match self {
            Self::Refused(problem) => return problem.text(locale),
            Self::Done(Done::Acted(FactAct::Confirm)) => BrainSay::DidConfirm,
            Self::Done(Done::Acted(FactAct::Dispute)) => BrainSay::DidDispute,
            Self::Done(Done::Acted(FactAct::Retract)) => BrainSay::DidRetract,
            Self::Done(Done::Acted(FactAct::Pin)) => BrainSay::DidPin,
            Self::Done(Done::Acted(FactAct::Unpin)) => BrainSay::DidUnpin,
            Self::Done(Done::Entered) => BrainSay::DidEnter,
            Self::Done(Done::Edited) => BrainSay::DidEdit,
            Self::Done(Done::Erased(_)) => BrainSay::DidErase,
            Self::Done(Done::Decided(Ruling::Approve)) => BrainSay::DidApprove,
            Self::Done(Done::Decided(Ruling::Reject)) => BrainSay::DidReject,
        };
        key.text(locale).to_owned()
    }
}

/// The Brain section.
#[derive(Debug, Clone, Default)]
pub struct BrainState {
    pub locale: Locale,
    pub chrome: PageChrome,
    pub tab: BrainTab,
    // Why: `None` until the host's read under the filter in force answers.
    pub facts: Option<FactsRead>,
    pub failed: Option<BrainProblem>,
    pub filter: FactFilter,
    pub search: TextEdit,
    pub query: String,
    pub reading_more: bool,
    pub opened: Option<FactOpen>,
    pub proposals: Option<Vec<ProposalRow>>,
    pub proposals_failed: Option<BrainProblem>,
    pub deciding: Option<(RowRef, Ruling)>,
    pub over: Option<Over>,
    pub acting: Option<FactAct>,
    pub saving: Option<Write>,
    pub reason: TextEdit,
    // Why: the form of a new fact.
    pub kind: TextEdit,
    pub subject: TextEdit,
    pub fields: TextEdit,
    // Why: the open fact's fields while they are edited.
    pub edit: TextEdit,
    pub draft_problem: Option<DraftProblem>,
    pub notice: Option<BrainNotice>,
}

fn matches(fact: &FactRow, query: &str) -> bool {
    let query = query.to_lowercase();
    [&fact.statement, &fact.subject, &fact.kind]
        .iter()
        .any(|text| text.to_lowercase().contains(&query))
}

impl BrainState {
    #[must_use]
    pub fn rows(&self) -> &[FactRow] {
        self.facts.as_ref().map_or(&[], |read| &read.rows)
    }

    #[must_use]
    pub fn fact(&self, id: &RowRef) -> Option<&FactRow> {
        self.rows().iter().find(|fact| &fact.id == id)
    }

    #[must_use]
    pub fn more(&self) -> bool {
        self.facts.as_ref().is_some_and(|read| read.more)
    }

    #[must_use]
    pub const fn narrowed(&self) -> bool {
        !self.query.is_empty() || !self.filter.is_empty()
    }

    // Why: the facts the search leaves, in the host's order; the filter was
    // applied by the host's read.
    #[must_use]
    pub fn listed(&self) -> Vec<&FactRow> {
        self.rows()
            .iter()
            .filter(|fact| self.query.is_empty() || matches(fact, &self.query))
            .collect()
    }

    // Why: the open fact as last read, or as the list holds it until then.
    #[must_use]
    pub fn open_row(&self) -> Option<&FactRow> {
        let open = self.opened.as_ref()?;
        open.row.as_ref().or_else(|| self.fact(&open.id))
    }

    pub fn proposals_in(&self, state: ProposalState) -> impl Iterator<Item = &ProposalRow> {
        self.proposals
            .iter()
            .flatten()
            .filter(move |proposal| proposal.state == state)
    }

    #[must_use]
    pub fn open_proposals(&self) -> usize {
        self.proposals_in(ProposalState::Open).count()
    }

    #[must_use]
    pub fn deciding_on(&self, id: &RowRef) -> Option<Ruling> {
        self.deciding
            .as_ref()
            .filter(|(at, _)| at == id)
            .map(|(_, verdict)| *verdict)
    }

    // Why: a fact is added from the facts once they have been read.
    #[must_use]
    pub fn takes_new(&self) -> bool {
        self.tab == BrainTab::Facts
            && matches!(
                self.load(),
                BrainLoad::Ready | BrainLoad::Empty | BrainLoad::Stale { .. }
            )
    }

    #[must_use]
    pub fn load(&self) -> BrainLoad {
        let l = self.locale;
        match (&self.facts, self.failed) {
            (None, None) => BrainLoad::Loading,
            (_, Some(problem)) if problem.is_standing() => BrainLoad::Refused {
                reason: problem.text(l),
            },
            (None, Some(problem)) => BrainLoad::Failed {
                cause: problem.text(l),
            },
            (Some(read), Some(problem)) => BrainLoad::Stale {
                since: read.at,
                cause: problem.text(l),
            },
            (Some(read), None) if read.rows.is_empty() => BrainLoad::Empty,
            (Some(_), None) => BrainLoad::Ready,
        }
    }
}
