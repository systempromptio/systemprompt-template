//! The client's brain as the answers the Brain section hears.
//!
//! What it read is shown as rows (`rows`), a failure as the problem the page
//! says, and only what changed since the last state it handed over. The
//! section's requests as the client takes them are in `ask`.

mod ask;
mod rows;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{BrainState as ClientBrain, MobileError};
use systemprompt_screens::brain::BrainFailure;
use systemprompt_ui_sections::brain::{
    BrainAnswer, BrainAsked, BrainCapability, BrainProblem, FactRead, FactsRead,
};

pub use ask::{action, decision, entered, fact_id, fields, filter, proposal_id};
pub use rows::fact_row;

use self::rows::{proposal_row, timeline_line};

#[must_use]
pub const fn failure_problem(failure: BrainFailure) -> BrainProblem {
    match failure {
        BrainFailure::Disabled => BrainProblem::Disabled,
        BrainFailure::NoInstance | BrainFailure::SignedOut => BrainProblem::SignIn,
        BrainFailure::Forbidden => BrainProblem::Forbidden,
        BrainFailure::NotFound => BrainProblem::NotFound,
        BrainFailure::Tombstoned => BrainProblem::Erased,
        BrainFailure::Conflict => BrainProblem::Conflict,
        BrainFailure::Invalid => BrainProblem::Invalid,
        BrainFailure::RateLimited => BrainProblem::Limit,
        BrainFailure::Unconfirmed | BrainFailure::Unreachable => BrainProblem::Unreachable,
        BrainFailure::Unexpected => BrainProblem::Unexpected,
    }
}

#[must_use]
pub const fn error_problem(error: &MobileError) -> BrainProblem {
    match error {
        MobileError::NotSignedIn => BrainProblem::SignIn,
        MobileError::Forbidden | MobileError::PolicyDenied => BrainProblem::Forbidden,
        MobileError::NotFound => BrainProblem::NotFound,
        MobileError::LimitRefused { .. } => BrainProblem::Limit,
        MobileError::Network => BrainProblem::Unreachable,
        MobileError::FeatureNotAdmitted { .. } => BrainProblem::Withheld {
            capability: BrainCapability::Facts,
        },
        _ => BrainProblem::Unexpected,
    }
}

const fn refused(asked: BrainAsked, failure: BrainFailure) -> BrainAnswer {
    BrainAnswer::Refused {
        asked,
        problem: failure_problem(failure),
    }
}

fn facts(next: &ClientBrain, now: DateTime<Utc>) -> Option<BrainAnswer> {
    if let Some(failure) = next.listing.facts.failure() {
        return Some(refused(BrainAsked::Read, failure));
    }
    let rows = next.listing.facts.ready()?.iter().map(fact_row).collect();
    Some(BrainAnswer::Facts(Box::new(FactsRead {
        rows,
        more: next.listing.next.is_some(),
        at: now,
    })))
}

fn proposals(next: &ClientBrain) -> Option<BrainAnswer> {
    let held = &next.proposals.proposals;
    if let Some(failure) = held.failure() {
        return Some(refused(BrainAsked::Proposals, failure));
    }
    let rows = held.ready()?.iter().map(proposal_row).collect();
    Some(BrainAnswer::Proposals(rows))
}

fn fact(next: &ClientBrain) -> Option<BrainAnswer> {
    let detail = next.detail.as_ref()?;
    if let Some(failure) = detail.fact.failure() {
        return Some(refused(BrainAsked::Fact, failure));
    }
    let row = fact_row(detail.fact.ready()?);
    let timeline = detail.timeline.ready().into_iter().flatten();
    Some(BrainAnswer::Fact(Box::new(FactRead {
        row,
        timeline: timeline.map(timeline_line).collect(),
    })))
}

// Why: the client hands over its whole state at every change, so only the
// parts that differ from `last` are answered: a read is not heard twice,
// and a refusal the person has dismissed does not come back. What a change
// did is answered by the call that made it (`live::brain`), not from here.
#[must_use]
pub fn answers(
    last: Option<&ClientBrain>,
    next: &ClientBrain,
    now: DateTime<Utc>,
) -> Vec<BrainAnswer> {
    let changed =
        |same: fn(&ClientBrain, &ClientBrain) -> bool| !last.is_some_and(|l| same(l, next));
    let mut out = Vec::new();
    if changed(|a, b| a.listing.facts == b.listing.facts && a.listing.next == b.listing.next) {
        out.extend(facts(next, now));
    }
    if changed(|a, b| a.listing.more_failed == b.listing.more_failed) {
        out.extend(
            next.listing
                .more_failed
                .map(|f| refused(BrainAsked::More, f)),
        );
    }
    if changed(|a, b| a.proposals.proposals == b.proposals.proposals) {
        out.extend(proposals(next));
    }
    if changed(|a, b| a.detail == b.detail) {
        out.extend(fact(next));
    }
    out
}
