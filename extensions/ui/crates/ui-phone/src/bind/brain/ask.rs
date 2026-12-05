//! The Brain section's requests as the client takes them: an act and a verdict
//! as the instance's own, a row as its typed id, a filter and a typed form as
//! what the instance reads.
//!
//! What the instance would not read is refused here, as the instance would
//! refuse it.

use serde_json::{Map, Value};
use systemprompt_identifiers::{BrainFactId, BrainProposalId, FactKindId};
use systemprompt_models::brain::{
    EnteredFact, EnteredStatus, FactScope, FactStatus as Held, SubjectKey,
};
use systemprompt_screens::brain::{Decision, FactAction, FactFilter as HeldFilter};
use systemprompt_ui_sections::brain::{
    BrainProblem, EnterDraft, FactAct, FactFilter, FactStatus, FieldLine, Ruling,
};
use systemprompt_ui_sections::row::RowRef;

const fn held_status(status: FactStatus) -> Held {
    match status {
        FactStatus::Candidate => Held::Candidate,
        FactStatus::Proposed => Held::Proposed,
        FactStatus::Confirmed => Held::Confirmed,
        FactStatus::Disputed => Held::Disputed,
        FactStatus::Stale => Held::Stale,
        FactStatus::Superseded => Held::Superseded,
        FactStatus::Retired => Held::Retired,
    }
}

#[must_use]
pub const fn action(act: FactAct) -> FactAction {
    match act {
        FactAct::Confirm => FactAction::Confirm,
        FactAct::Dispute => FactAction::Dispute,
        FactAct::Retract => FactAction::Retract,
        FactAct::Pin => FactAction::Pin,
        FactAct::Unpin => FactAction::Unpin,
    }
}

#[must_use]
pub const fn decision(verdict: Ruling) -> Decision {
    match verdict {
        Ruling::Approve => Decision::Approve,
        Ruling::Reject => Decision::Reject,
    }
}

// JSON: a typed line is sent as the number or the flag it spells, and as
// text otherwise; the instance checks it against the kind's declaration.
fn field_value(text: &str) -> Value {
    match serde_json::from_str::<Value>(text) {
        Ok(value @ (Value::Bool(_) | Value::Number(_))) => value,
        _ => Value::String(text.to_owned()),
    }
}

// JSON: the kind's fields go to the instance as one object of typed lines.
#[must_use]
pub fn fields(lines: &[FieldLine]) -> Map<String, Value> {
    lines
        .iter()
        .map(|line| (line.name.clone(), field_value(&line.value)))
        .collect()
}

pub fn fact_id(at: &RowRef) -> Result<BrainFactId, BrainProblem> {
    BrainFactId::try_new(at.as_str()).map_err(|_unparsable| BrainProblem::NotFound)
}

pub fn proposal_id(at: &RowRef) -> Result<BrainProposalId, BrainProblem> {
    BrainProposalId::try_new(at.as_str()).map_err(|_unparsable| BrainProblem::NotFound)
}

pub fn filter(filter: &FactFilter) -> Result<HeldFilter, BrainProblem> {
    let invalid = |_unparsable| BrainProblem::Invalid;
    Ok(HeldFilter {
        kind: HeldFilter::parse_kind(filter.kind.as_deref().unwrap_or_default())
            .map_err(invalid)?,
        subject: HeldFilter::parse_subject(filter.subject.as_deref().unwrap_or_default())
            .map_err(invalid)?,
        statuses: filter.statuses.iter().copied().map(held_status).collect(),
    })
}

// Why: a fact entered on the phone is the organisation's, as a candidate;
// the instance decides whether this account may add one.
pub fn entered(draft: &EnterDraft) -> Result<EnteredFact, BrainProblem> {
    let subject = SubjectKey::try_new(draft.subject.kind.clone(), draft.subject.id.clone())
        .map_err(|_unparsable| BrainProblem::Invalid)?;
    Ok(EnteredFact {
        kind: FactKindId::try_new(draft.kind.as_str())
            .map_err(|_unparsable| BrainProblem::Invalid)?,
        subject,
        fields: fields(&draft.fields),
        scope: FactScope::Org,
        topics: Vec::new(),
        status: EnteredStatus::default(),
        observed_at: None,
    })
}
