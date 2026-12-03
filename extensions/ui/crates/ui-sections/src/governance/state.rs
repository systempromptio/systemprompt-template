//! Governance as one window or one phone holds it: what was last read, why
//! the latest read failed, the search and filter that narrow the decisions,
//! and the decision opened.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::{Decision, DecisionFilter, GovernanceRead, Outcome};
use super::problem::GovernanceProblem;
use crate::row::RowRef;

/// Where the read stands, as a page draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernanceLoad {
    Loading,
    Ready,
    Empty,
    Failed {
        cause: String,
    },
    // Why: rows kept after a read that failed, with when they were fresh.
    Stale {
        since: DateTime<Utc>,
        cause: String,
    },
    Refused {
        reason: String,
    },
}

/// The Governance section.
#[derive(Debug, Clone, Default)]
pub struct GovernanceState {
    pub locale: Locale,
    // Why: `None` until the host's first read answers.
    pub read: Option<GovernanceRead>,
    pub failed: Option<GovernanceProblem>,
    pub search: TextEdit,
    pub query: String,
    pub filter: DecisionFilter,
    pub opened: Option<RowRef>,
    pub choosing_filter: bool,
    pub reading_older: bool,
    // Why: the last press the host refused, said until the next one.
    pub notice: Option<GovernanceProblem>,
}

fn matches(decision: &Decision, query: &str) -> bool {
    let query = query.to_lowercase();
    let policy = decision.policy.as_deref().unwrap_or_default();
    [decision.tool.as_str(), decision.subject.as_str(), policy]
        .iter()
        .any(|text| text.to_lowercase().contains(&query))
}

impl GovernanceState {
    #[must_use]
    pub fn decision(&self, id: &RowRef) -> Option<&Decision> {
        self.read.as_ref()?.decisions.iter().find(|d| &d.id == id)
    }

    #[must_use]
    pub fn decisions(&self) -> &[Decision] {
        self.read.as_ref().map_or(&[], |read| &read.decisions)
    }

    #[must_use]
    pub fn more(&self) -> bool {
        self.read.as_ref().is_some_and(|read| read.more)
    }

    #[must_use]
    pub fn narrowed(&self) -> bool {
        !self.query.is_empty() || self.filter != DecisionFilter::All
    }

    // Why: the decisions the filter and the search leave, in the host's
    // order. `own` is the session the host has open, for the session filter.
    #[must_use]
    pub fn listed(&self, own: Option<&RowRef>) -> Vec<&Decision> {
        self.decisions()
            .iter()
            .filter(|d| match self.filter {
                DecisionFilter::All => true,
                DecisionFilter::Allowed => d.outcome.went_ahead(),
                DecisionFilter::Denied => d.outcome == Outcome::Denied,
                DecisionFilter::Session => own.is_some() && d.session.as_ref() == own,
            })
            .filter(|d| self.query.is_empty() || matches(d, &self.query))
            .collect()
    }

    #[must_use]
    pub fn load(&self) -> GovernanceLoad {
        let l = self.locale;
        match (&self.read, &self.failed) {
            (None, None) => GovernanceLoad::Loading,
            (None, Some(problem @ GovernanceProblem::Withheld { .. })) => {
                GovernanceLoad::Refused {
                    reason: problem.text(l),
                }
            },
            (None, Some(problem)) => GovernanceLoad::Failed {
                cause: problem.text(l),
            },
            (Some(read), Some(problem)) => GovernanceLoad::Stale {
                since: read.at,
                cause: problem.text(l),
            },
            (Some(read), None) if read.decisions.is_empty() && read.rules.is_empty() => {
                GovernanceLoad::Empty
            },
            (Some(_), None) => GovernanceLoad::Ready,
        }
    }
}
