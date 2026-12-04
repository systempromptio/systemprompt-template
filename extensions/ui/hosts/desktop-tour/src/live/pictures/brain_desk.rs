//! Brain's review queue with two disputes and two proposals, and one fact
//! open with its declared fields being edited.

use serde_json::{Value, json};
use systemprompt_ui_desktop::live::destinations::brain::{self, BrainEvent};
use systemprompt_ui_desktop::live::{Event, LiveApp};
use systemprompt_ui_views::brain::{BrainIntent, BrainTab};
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled};
use super::brain::{FACTS, WHEN, fact, fact_id, listed};
use super::brain_tabs::tabbed;

fn kind(id: &str, subject: &str, fields: &[(&str, &str, bool)]) -> Value {
    let fields: Vec<Value> = fields
        .iter()
        .map(|(name, kind, required)| {
            json!({ "name": name, "type": kind, "required": required })
        })
        .collect();
    json!({
        "kind": id,
        "subject": subject,
        "description": null,
        "fields": fields,
        "topics": [],
        "review_after_days": null
    })
}

fn dispute(n: usize, fact: usize, (kind, reason): (&str, &str)) -> Value {
    json!({
        "id": format!("4d2a8c6e-5f1b-4a3c-8d97-{n:012x}"),
        "fact_id": fact_id(fact),
        "fact_statement": FACTS[fact].2,
        "fact_kind": kind,
        "reason": reason,
        "candidate": null,
        "similarity": 0.82,
        "status": "open",
        "resolution": null,
        "opened_at": WHEN,
        "resolved_by": null,
        "resolved_at": null
    })
}

pub(super) fn brain_review(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tabbed(o, BrainTab::Review)?;
    let disputes = vec![
        dispute(0, 7, ("decision", "The renewal raised the price to 52,000")),
        dispute(1, 4, ("fact", "Release notes moved to the first Tuesday")),
    ];
    let page = decode(json!({ "disputes": disputes, "next": null }))?;
    app.on(Event::Brain(BrainEvent::Disputes(Ok(page))));
    let proposals = [
        ("Merge Price point into Decision", "fact_actions"),
        ("Review preferences every 90 days", "config_diff"),
    ]
    .iter()
    .enumerate()
    .map(|(n, (summary, kind))| {
        decode(json!({
            "id": format!("0b6f2d4e-1a3c-4e5f-8a7b-{n:012x}"),
            "analysis": "coverage",
            "kind": kind,
            "status": "open",
            "summary": summary,
            "body": {},
            "created_at": WHEN,
            "decided_by": null,
            "decided_at": null
        }))
    })
    .collect::<Result<Vec<_>, _>>()?;
    app.on(Event::Brain(BrainEvent::Proposals(Ok(proposals))));
    Ok(settled(app))
}

pub(super) fn brain_edit(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    let kinds = decode(json!([
        kind(
            "decision",
            "topic",
            &[
                ("client", "entity", true),
                ("summary", "text", true),
                ("decided_on", "date", false),
            ],
        ),
        kind(
            "preference",
            "topic",
            &[
                ("person", "entity", true),
                ("preference", "text", true),
                ("strong", "bool", false),
            ],
        ),
    ]))?;
    app.on(Event::Brain(BrainEvent::Kinds(Ok(kinds))));
    let at = RowRef(fact_id(3));
    brain::show_fact(&mut app, &at);
    let id = app
        .brain
        .listing
        .selected
        .clone()
        .ok_or(SceneError::Unmet("the fact did not open"))?;
    let body = decode(fact(3, FACTS[3]))?;
    app.on(Event::Brain(BrainEvent::Fact {
        id,
        fact: Box::new(Ok(body)),
        timeline: Ok(Vec::new()),
    }));
    brain::intent(&mut app, BrainIntent::EditFields(at));
    if app.brain.editing.is_none() {
        return Err(SceneError::Unmet("the fact's fields did not open for editing"));
    }
    Ok(settled(app))
}
