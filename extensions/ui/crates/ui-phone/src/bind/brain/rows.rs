//! What the client holds of the brain as the section's rows: a fact with
//! what may be done to it, a revision of its timeline and a proposal.

use serde_json::Value;
use systemprompt_models::brain::{
    BrainFact, BrainProposal, FactRevision, FactScope, FactSource, FactStatus as Held,
    ProposalKind as HeldKind, ProposalStatus, RevisionChange, ScopeMove,
};
use systemprompt_screens::brain::FactAction;
use systemprompt_ui_sections::brain::{
    Audience, FactAct, FactChange, FactRow, FactStatus, FieldLine, Origin, ProposalKind,
    ProposalRow, ProposalState, ScopeMoveLine, TimelineLine,
};
use systemprompt_ui_sections::row::RowRef;

const fn status(held: Held) -> FactStatus {
    match held {
        Held::Candidate => FactStatus::Candidate,
        Held::Proposed => FactStatus::Proposed,
        Held::Confirmed => FactStatus::Confirmed,
        Held::Disputed => FactStatus::Disputed,
        Held::Stale => FactStatus::Stale,
        Held::Superseded => FactStatus::Superseded,
        Held::Retired => FactStatus::Retired,
    }
}

const fn act(action: FactAction) -> FactAct {
    match action {
        FactAction::Confirm => FactAct::Confirm,
        FactAction::Dispute => FactAct::Dispute,
        FactAction::Retract => FactAct::Retract,
        FactAction::Pin => FactAct::Pin,
        FactAction::Unpin => FactAct::Unpin,
    }
}

fn origin(source: &FactSource) -> Origin {
    match source {
        FactSource::EnteredBy { .. } => Origin::Entered,
        FactSource::Document { .. } => Origin::Document,
        FactSource::Comment { .. } => Origin::Comment,
        FactSource::Session { .. } => Origin::Session,
        FactSource::Run { .. } => Origin::Run,
        FactSource::Aggregate { .. } => Origin::Aggregate,
        FactSource::External { system, .. } => Origin::External(system.clone()),
    }
}

// JSON: a field's value is typed by its kind's declaration on the instance;
// text is shown bare and anything else as the instance wrote it.
fn field_text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

#[must_use]
pub fn fact_row(fact: &BrainFact) -> FactRow {
    FactRow {
        id: RowRef(fact.id.to_string()),
        statement: fact.statement.clone(),
        kind: fact.kind.to_string(),
        subject: fact.subject.to_string(),
        origin: origin(&fact.source),
        status: status(fact.status),
        pinned: fact.pinned,
        observed: fact.observed_at,
        updated: fact.updated_at,
        fields: fact
            .fields
            .iter()
            .map(|(name, value)| FieldLine {
                name: name.clone(),
                value: field_text(value),
            })
            .collect(),
        acts: FactAction::available(fact).into_iter().map(act).collect(),
    }
}

const fn change(held: RevisionChange) -> FactChange {
    match held {
        RevisionChange::Created => FactChange::Created,
        RevisionChange::Revised => FactChange::Revised,
        RevisionChange::Merged => FactChange::Merged,
        RevisionChange::FieldsEdited => FactChange::FieldsEdited,
        RevisionChange::Confirmed => FactChange::Confirmed,
        RevisionChange::Disputed => FactChange::Disputed,
        RevisionChange::DisputeResolved => FactChange::DisputeResolved,
        RevisionChange::Staled => FactChange::Staled,
        RevisionChange::Superseded => FactChange::Superseded,
        RevisionChange::Retracted => FactChange::Retracted,
        RevisionChange::Pinned => FactChange::Pinned,
        RevisionChange::Unpinned => FactChange::Unpinned,
        RevisionChange::ReviewDue => FactChange::ReviewDue,
        RevisionChange::Expired => FactChange::Expired,
        RevisionChange::Rescoped => FactChange::Rescoped,
    }
}

fn audience(scope: &FactScope) -> Audience {
    match scope {
        FactScope::User(user) => Audience::Person(user.to_string()),
        FactScope::Project(key) => Audience::Project(key.clone()),
        FactScope::Group(key) => Audience::Group(key.clone()),
        FactScope::Org => Audience::Org,
    }
}

fn moved(held: &ScopeMove) -> ScopeMoveLine {
    ScopeMoveLine {
        from: held.from.as_ref().map(audience),
        to: held.to.as_ref().map(audience),
    }
}

pub(super) fn timeline_line(revision: &FactRevision) -> TimelineLine {
    TimelineLine {
        revision: revision.revision.max(0).unsigned_abs(),
        change: change(revision.change),
        actor: revision.actor.as_ref().map(ToString::to_string),
        status: status(revision.status),
        moved: revision.moved.as_ref().map(moved),
        at: revision.recorded_at,
    }
}

pub(super) fn proposal_row(proposal: &BrainProposal) -> ProposalRow {
    ProposalRow {
        id: RowRef(proposal.id.to_string()),
        summary: proposal.summary.clone(),
        analysis: proposal.body.analysis().to_owned(),
        kind: match proposal.body.kind() {
            HeldKind::ConfigDiff => ProposalKind::Settings,
            HeldKind::FactActions => ProposalKind::Facts,
        },
        state: match proposal.status {
            ProposalStatus::Open => ProposalState::Open,
            ProposalStatus::Approved => ProposalState::Approved,
            ProposalStatus::Rejected => ProposalState::Rejected,
        },
        at: proposal.decided_at.unwrap_or(proposal.created_at),
    }
}
