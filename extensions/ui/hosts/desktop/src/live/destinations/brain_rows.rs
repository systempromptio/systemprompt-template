//! The Brain's rows as the page draws them, reduced from core's records.

use std::collections::BTreeMap;

use chrono::{DateTime, Local, Utc};
use systemprompt_harness::client::screen::brain::Load;
use systemprompt_models::brain::{
    BrainFact, BrainProposal, FactRevision, FactSource, FactStatus, ProposalKind,
};
use systemprompt_ui_views::brain::{
    FactBody, FactOrigin, FactRow, FactState, MemoryProposal, ProposalEffect, Recorder,
    TimelineLine, origin_words,
};
use systemprompt_ui_views::drive::When;

use super::brain::row;
use super::brain_views_rows::title;

const SYSTEM: &str = "system";

pub(super) fn when(at: DateTime<Utc>, now: DateTime<Utc>) -> When {
    When {
        ago_ms: (now - at).num_milliseconds(),
        absolute: at
            .with_timezone(&Local)
            .format("%e %b %Y, %H:%M")
            .to_string(),
    }
}

pub(super) fn map_load<T, U>(load: &Load<T>, f: impl FnOnce(&T) -> U) -> Load<U> {
    match load {
        Load::Idle => Load::Idle,
        Load::Loading => Load::Loading,
        Load::Ready(value) => Load::Ready(f(value)),
        Load::Failed(failure) => Load::Failed(*failure),
    }
}

pub(super) fn fact_row(fact: &BrainFact, now: DateTime<Utc>) -> FactRow {
    FactRow {
        id: row(fact.id.as_str()),
        statement: fact.statement.clone(),
        kind: fact.kind.as_str().to_owned(),
        kind_name: fact.kind.as_str().to_owned(),
        subject: fact.subject.to_string(),
        source: origin_words(&origin(&fact.source)),
        status: state(fact.status),
        pinned: fact.pinned,
        when: when(fact.observed_at, now),
        topics: fact.topics.iter().map(ToString::to_string).collect(),
        source_key: source_key(&fact.source),
        can_confirm: !fact.status.is_terminal() && fact.status != FactStatus::Confirmed,
        can_remove: !fact.status.is_terminal(),
        can_govern: false,
        review: fact
            .review_after
            .filter(|_| fact.is_review_due(now))
            .map(|due| when(due, now)),
    }
}

const fn state(status: FactStatus) -> FactState {
    match status {
        FactStatus::Candidate => FactState::Candidate,
        FactStatus::Proposed => FactState::Proposed,
        FactStatus::Confirmed => FactState::Confirmed,
        FactStatus::Disputed => FactState::Disputed,
        FactStatus::Stale => FactState::Stale,
        FactStatus::Superseded => FactState::Superseded,
        FactStatus::Retired => FactState::Retired,
    }
}
fn source_key(source: &FactSource) -> Option<String> {
    match source {
        FactSource::Document { document_id, .. } | FactSource::Comment { document_id, .. } => {
            Some(format!("document:{document_id}"))
        },
        FactSource::Session { session_id, .. } => Some(format!("session:{session_id}")),
        FactSource::Run { run_id } => Some(format!("run:{run_id}")),
        FactSource::EnteredBy { .. }
        | FactSource::External { .. }
        | FactSource::Aggregate { .. } => None,
    }
}
fn origin(source: &FactSource) -> FactOrigin {
    match source {
        FactSource::Document { .. } => FactOrigin::Document,
        FactSource::Comment { .. } => FactOrigin::Comment,
        FactSource::Session { .. } => FactOrigin::Session,
        FactSource::EnteredBy { .. } => FactOrigin::Entered,
        FactSource::External { system, .. } => FactOrigin::External(system.clone()),
        FactSource::Run { .. } => FactOrigin::Run,
        FactSource::Aggregate { .. } => FactOrigin::Aggregate,
    }
}

const fn proposal_kind(kind: ProposalKind) -> &'static str {
    match kind {
        ProposalKind::ConfigDiff => "Configuration change",
        ProposalKind::FactActions => "Fact changes",
    }
}

pub(super) fn card(proposal: &BrainProposal, now: DateTime<Utc>) -> MemoryProposal {
    MemoryProposal {
        id: row(proposal.id.as_str()),
        remember: proposal.summary.clone(),
        kind: proposal_kind(proposal.body.kind()).to_owned(),
        source: proposal.body.analysis().to_owned(),
        when: when(proposal.created_at, now),
        change: match proposal.body.kind() {
            ProposalKind::ConfigDiff => ProposalEffect::ConfigDiff,
            ProposalKind::FactActions => ProposalEffect::FactActions,
        },
    }
}

// JSON: `BrainFact.fields` is core's open map, shaped by each fact kind's
// own schema; a string is shown as written and anything else as its JSON text.
pub(super) fn field_text(value: &serde_json::Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn recorder(source: &FactSource, people: &BTreeMap<String, String>) -> Option<Recorder> {
    let FactSource::EnteredBy { user_id } = source else {
        return None;
    };
    Some(
        people
            .get(user_id.as_str())
            .map_or(Recorder::Teammate, |name| Recorder::Named(name.clone())),
    )
}

pub(super) fn body(
    fact: &BrainFact,
    (timeline, people): (&Load<Vec<FactRevision>>, &BTreeMap<String, String>),
    now: DateTime<Utc>,
) -> FactBody {
    let mut fields = vec![
        ("Kind".to_owned(), title(fact.kind.as_str())),
        ("Subject".to_owned(), fact.subject.to_string()),
        ("Status".to_owned(), title(fact.status.as_str())),
    ];
    fields.extend(fact.fields.iter().map(|(k, v)| (title(k), field_text(v))));
    let timeline = timeline
        .ready()
        .into_iter()
        .flatten()
        .map(|r| TimelineLine {
            id: row(r.id.as_str()),
            change: title(r.change.as_str()),
            by: r.actor.as_ref().map_or_else(
                || SYSTEM.to_owned(),
                |actor| people.get(actor.as_str()).cloned().unwrap_or_default(),
            ),
            when: when(r.recorded_at, now),
        })
        .collect();
    FactBody {
        statement: fact.statement.clone(),
        source: origin_words(&origin(&fact.source)),
        entered: recorder(&fact.source, people),
        when: when(fact.observed_at, now),
        fields,
        timeline,
    }
}
