//! The Brain's rows as the page draws them: a fact's row and its open
//! body with its timeline, a proposal's card, and a load mapped through.

use chrono::{DateTime, Local, Utc};
use systemprompt_harness::client::screen::brain::Load;
use systemprompt_models::brain::{
    BrainFact, BrainProposal, FactRevision, FactSource, FactStatus, ProposalKind,
};
use systemprompt_ui_views::brain::{
    FactBody, FactOrigin, FactRow, MemoryProposal, TimelineLine, origin_words,
};
use systemprompt_ui_views::drive::When;

use super::brain::row;

const SYSTEM: &str = "system";

fn when(at: DateTime<Utc>, now: DateTime<Utc>) -> When {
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
        subject: fact.subject.to_string(),
        source: origin_words(&origin(&fact.source)),
        status: fact.status.as_str().to_owned(),
        pinned: fact.pinned,
        when: when(fact.observed_at, now),
        topics: fact.topics.iter().map(ToString::to_string).collect(),
        source_key: source_key(&fact.source),
        can_confirm: !fact.status.is_terminal() && fact.status != FactStatus::Confirmed,
        can_remove: !fact.status.is_terminal(),
    }
}

// Why: facts drawn from one document, session or run are tied in the graph;
// a fact entered by hand, from another system or summed across sessions
// shares its source with none in particular.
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

// Why: a row names where a fact came from in words; the source's ids and
// keys stay in the detail, which shows the source's own label.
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
        kind: proposal_kind(proposal.kind).to_owned(),
        source: proposal.analysis.clone(),
        when: when(proposal.created_at, now),
    }
}

// JSON: `BrainFact.fields` is core's open map, shaped by each fact kind's
// own schema; a string is shown as written and anything else as its JSON text.
fn field_text(value: &serde_json::Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

pub(super) fn body(
    fact: &BrainFact,
    timeline: &Load<Vec<FactRevision>>,
    now: DateTime<Utc>,
) -> FactBody {
    let mut fields = vec![
        ("Kind".to_owned(), fact.kind.as_str().to_owned()),
        ("Subject".to_owned(), fact.subject.to_string()),
        ("Status".to_owned(), fact.status.as_str().to_owned()),
    ];
    fields.extend(fact.fields.iter().map(|(k, v)| (k.clone(), field_text(v))));
    let timeline = timeline
        .ready()
        .into_iter()
        .flatten()
        .map(|r| TimelineLine {
            id: row(r.id.as_str()),
            change: r.change.as_str().to_owned(),
            by: r
                .actor
                .as_ref()
                .map_or_else(|| SYSTEM.to_owned(), ToString::to_string),
            when: when(r.recorded_at, now),
        })
        .collect();
    FactBody {
        statement: fact.statement.clone(),
        source: fact.source.label(),
        when: when(fact.observed_at, now),
        fields,
        timeline,
    }
}
