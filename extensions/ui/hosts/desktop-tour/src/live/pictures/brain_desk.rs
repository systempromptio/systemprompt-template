//! Brain's review tab as an admin sees it, with the example disputes and
//! proposals, and one fact open with its declared fields being edited.

use serde_json::{Value, json};
use systemprompt_ui_desktop::live::destinations::brain::{self, BrainEvent};
use systemprompt_ui_desktop::live::{Event, LiveApp};
use systemprompt_ui_views::brain::fixtures::data_more;
use systemprompt_ui_views::brain::{
    BrainIntent, BrainTab, Dispute, MemoryProposal, ProposalEffect,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled};
use super::brain::{OPEN, WHEN, fact_id, fixture_index, opened};
use super::brain_tabs::{overview, tabbed};

// JSON: a scene fixture is the instance's wire payload.
fn dispute(n: usize, row: &Dispute) -> Value {
    json!({
        "id": format!("4d2a8c6e-5f1b-4a3c-8d97-{n:012x}"),
        "fact_id": fact_id(fixture_index(&row.fact.0)),
        "fact_statement": row.statement,
        "fact_kind": row.kind,
        "reason": row.reason,
        "candidate": null,
        "similarity": 0.82,
        "status": "open",
        "resolution": null,
        "opened_at": WHEN,
        "resolved_by": null,
        "resolved_at": null,
        "can_govern": row.can_resolve
    })
}

// JSON: a scene fixture is the instance's wire payload.
fn proposal(n: usize, row: &MemoryProposal) -> Value {
    // Why: core decodes a known analysis's body by its kind: coverage notes
    // act on facts, bloat diffs change the configuration.
    let (analysis, kind, body) = match row.change {
        ProposalEffect::FactActions => (
            "coverage",
            "fact_actions",
            json!({ "project": null, "recalls": 12, "empty": 3, "action": "add_kind_or_pathway" }),
        ),
        ProposalEffect::ConfigDiff => (
            "bloat",
            "config_diff",
            json!({ "kind": "decision", "facts": 40, "injections": 0, "action": "raise_materiality" }),
        ),
    };
    json!({
        "id": format!("0b6f2d4e-1a3c-4e5f-8a7b-{n:012x}"),
        "analysis": analysis,
        "kind": kind,
        "status": "open",
        "summary": row.remember,
        "body": body,
        "created_at": WHEN,
        "decided_by": null,
        "decided_at": null
    })
}

pub(super) fn brain_review(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tabbed(o, BrainTab::Review)?;
    let admin = decode(overview(true))?;
    app.on(Event::Brain(BrainEvent::Overview(Box::new(Ok(admin)))));
    let disputes: Vec<Value> = data_more::disputes()
        .iter()
        .enumerate()
        .map(|(n, d)| dispute(n, d))
        .collect();
    let page = decode(json!({ "disputes": disputes, "next": null }))?;
    app.on(Event::Brain(BrainEvent::Disputes(Ok(page))));
    let proposals = data_more::proposals()
        .iter()
        .enumerate()
        .map(|(n, p)| decode(proposal(n, p)))
        .collect::<Result<Vec<_>, _>>()?;
    app.on(Event::Brain(BrainEvent::Proposals(Ok(proposals))));
    if !app.brain.admin() {
        return Err(SceneError::Unmet("the review tab is not read as an admin"));
    }
    Ok(settled(app))
}

pub(super) fn brain_edit(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = opened(o)?;
    brain::intent(&mut app, BrainIntent::EditFields(RowRef(fact_id(OPEN))));
    if app.brain.editing.is_none() {
        return Err(SceneError::Unmet(
            "the fact's fields did not open for editing",
        ));
    }
    Ok(settled(app))
}
