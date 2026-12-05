//! Brain at its other tabs: the overview, the subject graph, and the recall
//! activity with and without one recall open.

use serde_json::{Value, json};
use systemprompt_ui_desktop::live::destinations::brain::{self, BrainEvent};
use systemprompt_ui_desktop::live::{Event, LiveApp};
use systemprompt_ui_views::brain::{BrainIntent, BrainTab};
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled};
use super::brain::{WHEN, fact_id, listed, statement};

const PRINCIPAL: &str = "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45";

const RECALLS: [(&str, &str, &str, u32, u32); 3] = [
    ("Claude Code", "a91f02c4", "2026-11-20T09:40:00Z", 3, 3),
    ("Claude Desktop", "77be1d90", "2026-11-20T09:02:00Z", 4, 0),
    ("Claude Code", "0c3e88aa", "2026-11-19T08:29:00Z", 8, 5),
];

const NODES: [(&str, &str, &str, u32, &str); 11] = [
    ("client", "acme", "Acme", 14, "decision"),
    ("client", "zenith", "Zenith", 6, "decision"),
    ("client", "northwind", "Northwind", 4, "decision"),
    ("client", "globex", "Globex", 3, "decision"),
    ("client", "initech", "Initech", 2, "decision"),
    ("person", "dana", "Dana Whitfield", 9, "preference"),
    ("person", "ada", "Ada Okafor", 5, "preference"),
    ("person", "priya", "Priya Raman", 4, "preference"),
    ("person", "tom", "Tom Berg", 2, "preference"),
    ("tier", "enterprise", "Enterprise tier", 7, "price_point"),
    ("tier", "team", "Team tier", 3, "price_point"),
];

const LINKS: [(usize, usize, &str); 9] = [
    (0, 5, "owner"),
    (0, 9, "tier"),
    (1, 5, "owner"),
    (1, 10, "tier"),
    (2, 7, "contact"),
    (3, 6, "owner"),
    (4, 8, "contact"),
    (6, 5, "reports_to"),
    (3, 9, "tier"),
];

fn recall_id(n: usize) -> String {
    format!("7c1e5a90-3b2d-4f6a-9e81-{n:012x}")
}

// JSON: a scene fixture is the instance's wire payload.
fn recall(
    n: usize,
    (client, session, at, injected, withheld): (&str, &str, &str, u32, u32),
) -> Value {
    json!({
        "id": recall_id(n),
        "at": at,
        "principal_user_id": PRINCIPAL,
        "session_id": session,
        "gateway_conversation_id": null,
        "client": client,
        "project": (n == 0).then_some("enterprise-demo"),
        "workflow": null,
        "tokens": 640,
        "skipped": null,
        "injected_count": injected,
        "withheld_count": withheld
    })
}

// JSON: a scene fixture is the instance's wire payload.
fn injected(fact: usize, kind: &str, outcome: &str) -> Value {
    json!({
        "fact_id": fact_id(fact),
        "revision": 1,
        "kind": kind,
        "statement": statement(fact),
        "rerank": fact + 1,
        "outcome": outcome
    })
}

// JSON: a scene fixture is the instance's wire payload.
fn health(
    id: &str,
    name: &str,
    live: i64,
    due: i64,
    (cited, corrected): (Option<f64>, Option<f64>),
) -> Value {
    json!({
        "kind": id,
        "description": name,
        "counts": {
            "candidate": 0,
            "proposed": due,
            "confirmed": live - due,
            "disputed": 0,
            "stale": 0,
            "superseded": 0,
            "retired": 0
        },
        "live": live,
        "review_due": due,
        "injected": live * 3,
        "cited": live,
        "corrected": i64::from(corrected.is_some()),
        "cited_rate": cited,
        "corrected_rate": corrected,
        "open_disputes": 0
    })
}

// JSON: a scene fixture is the instance's wire payload.
pub(super) fn overview(is_admin: bool) -> Value {
    let mut body = json!({
        "scope": "global",
        "totals": {
            "candidate": 0,
            "proposed": 7,
            "confirmed": 1_275,
            "disputed": 2,
            "stale": 0,
            "superseded": 31,
            "retired": 12
        },
        "kinds": [
            health("decision", "Decision", 812, 4, (Some(0.42), Some(0.03))),
            health("preference", "Preference", 391, 1, (Some(0.18), None)),
            health("price_point", "Price point", 81, 2, (None, None)),
        ],
        "personal_facts": 46,
        "open_proposals": 7,
        "open_disputes": 2,
        "recalls_30d": 640,
        "injected_30d": 3_912
    });
    body["is_admin"] = Value::Bool(is_admin);
    body
}

pub(super) fn tabbed(o: &Observed, tab: BrainTab) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    brain::intent(&mut app, BrainIntent::Tab(tab));
    Ok(app)
}

fn recalled(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tabbed(o, BrainTab::Activity)?;
    let recalls: Vec<Value> = RECALLS
        .iter()
        .enumerate()
        .map(|(n, r)| recall(n, *r))
        .collect();
    let page = decode(json!({ "recalls": recalls, "next": null }))?;
    app.on(Event::Brain(BrainEvent::Recalls {
        generation: app.brain.reads.recalls_asked,
        appending: false,
        result: Ok(page),
    }));
    Ok(app)
}

pub(super) fn brain_overview(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tabbed(o, BrainTab::Overview)?;
    let body = decode(overview(false))?;
    app.on(Event::Brain(BrainEvent::Overview(Box::new(Ok(body)))));
    Ok(settled(app))
}

pub(super) fn brain_graph(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tabbed(o, BrainTab::Graph)?;
    let nodes: Vec<Value> = NODES
        .iter()
        .map(|(kind, id, name, facts, of)| {
            json!({
                "subject_kind": kind,
                "subject_id": id,
                "display_name": name,
                "fact_count": facts,
                "kinds": [of],
                "topics": []
            })
        })
        .collect();
    let edges: Vec<Value> = LINKS
        .iter()
        .enumerate()
        .map(|(n, (from, to, field))| {
            json!({
                "from": { "kind": NODES[*from].0, "id": NODES[*from].1 },
                "to": { "kind": NODES[*to].0, "id": NODES[*to].1 },
                "via_kind": NODES[*from].4,
                "via_field": field,
                "fact_id": fact_id(n)
            })
        })
        .collect();
    let graph = decode(json!({ "nodes": nodes, "edges": edges, "truncated": false }))?;
    app.on(Event::Brain(BrainEvent::Graph {
        generation: app.brain.reads.graph_asked,
        result: Box::new(Ok(graph)),
    }));
    Ok(settled(app))
}

pub(super) fn brain_activity(o: &Observed) -> Result<LiveApp, SceneError> {
    recalled(o).map(settled)
}

pub(super) fn brain_recall(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = recalled(o)?;
    brain::intent(&mut app, BrainIntent::OpenRecall(RowRef(recall_id(0))));
    let id = decode(json!(recall_id(0)))?;
    let mut detail = recall(0, RECALLS[0]);
    detail["as_of"] = json!(WHEN);
    detail["reranker"] = Value::Null;
    detail["injected"] = json!([
        injected(0, "decision", "cited"),
        injected(4, "price_point", "corrected"),
        injected(2, "preference", "none"),
    ]);
    detail["withheld"] = json!([
        { "reason": "budget", "count": 2 },
        { "reason": "disputed", "count": 1 }
    ]);
    let detail = decode(detail)?;
    app.on(Event::Brain(BrainEvent::Recall {
        id,
        result: Box::new(Ok(detail)),
    }));
    Ok(settled(app))
}
