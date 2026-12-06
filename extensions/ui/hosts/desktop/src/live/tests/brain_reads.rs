//! The Brain's wired reads: the overview and who is an admin, search
//! switching between core's ranked search and the listing, recalls by day,
//! the subject graph, disputes resolved, and a refused read kept as refused.

use chrono::Utc;
use systemprompt_device_members::brain::{BrainFeed, BrainStatus};
use systemprompt_harness::client::screen::brain::{BrainFailure, Load};
use systemprompt_models::brain::client::DisputeOutcome;
use systemprompt_ui_views::brain::{BrainIntent, BrainTab, RecallAudience, Resolution};
use systemprompt_ui_views::components::graph::GraphIntent;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::brain::{BrainEffect, BrainEvent, ID};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

const DISPUTE: &str = "6a1f2d4e-1a3c-4e5f-8a7b-9c0d1e2f3a4b";
const RECALL: &str = "7b1f2d4e-1a3c-4e5f-8a7b-9c0d1e2f3a4b";
const FACT: &str = "m_1c2d3e4f5a6b4c7d8e9f0a1b2c3d4e5f";

fn json<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|e| panic!("{e}"))
}

fn counts() -> serde_json::Value {
    serde_json::json!({"candidate": 0, "proposed": 0, "confirmed": 3, "disputed": 0, "stale": 0, "superseded": 0, "retired": 0})
}

pub(super) fn overview(scope: &str) -> Event {
    overview_as(scope, Some(scope == "global"))
}

pub(super) fn overview_as(scope: &str, is_admin: Option<bool>) -> Event {
    let mut body = serde_json::json!({
            "scope": scope,
            "totals": counts(),
            "kinds": [
                {"kind": "decision", "counts": counts(), "live": 3, "review_due": 0, "injected": 0,
                 "cited": 0, "corrected": 0, "open_disputes": 0}
            ],
            "personal_facts": 0,
            "open_disputes": 0,
            "recalls_30d": 2,
            "injected_30d": 5
    });
    if let Some(is_admin) = is_admin {
        body["is_admin"] = serde_json::Value::Bool(is_admin);
    }
    Event::Brain(BrainEvent::Overview(Box::new(Ok(json(body)))))
}

fn open_brain() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.on(Event::Brain(BrainEvent::Feed(BrainFeed {
        status: BrainStatus::Enabled,
        ..BrainFeed::default()
    })));
    app
}

fn brain_effects(app: &mut LiveApp) -> Vec<BrainEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Brain(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

#[test]
fn opening_reads_the_overview_kinds_topics_and_disputes() {
    let mut app = open_brain();
    let asked = brain_effects(&mut app);
    for want in ["Overview", "Kinds", "Topics", "Disputes"] {
        assert!(
            asked.iter().any(|e| format!("{e:?}").starts_with(want)),
            "no {want} read"
        );
    }
}

#[test]
fn a_global_overview_makes_an_admin_and_flags_kinds_never_recalled() {
    let mut app = open_brain();
    app.on(overview("caller"));
    let model = app.brain.model(true, Utc::now());
    assert!(!model.admin);
    app.on(overview("global"));
    let model = app.brain.model(true, Utc::now());
    assert!(model.admin);
    let Load::Ready(view) = &model.overview else {
        panic!("overview read")
    };
    assert_eq!(view.recalled, 5);
    assert_eq!(view.never_recalled().len(), 1, "live facts, never injected");
    assert_eq!(view.kinds[0].name, "Decision", "a kind reads as words");
}

#[test]
fn a_kind_is_named_by_its_id_and_described_by_its_declaration() {
    let mut app = open_brain();
    app.on(Event::Brain(BrainEvent::Kinds(Ok(json(
        serde_json::json!([
            {"kind": "partner_tier", "subject": "tier", "description": "A partner programme tier.",
             "fields": [], "topics": []},
            {"kind": "decision", "subject": "client", "fields": [], "topics": []}
        ]),
    )))));
    app.on(overview("global"));
    let model = app.brain.model(true, Utc::now());
    let names: Vec<&str> = model.kind_list.iter().map(|k| k.name.as_str()).collect();
    assert_eq!(names, ["Partner tier", "Decision"]);
    assert_eq!(model.kind_list[0].description, "A partner programme tier.");
    assert_eq!(model.kind_list[1].description, "");
    let Load::Ready(view) = &model.overview else {
        panic!("overview read")
    };
    assert_eq!(
        view.kinds[0].name, "Decision",
        "no description: the id as words"
    );
}

#[test]
fn only_an_admin_reads_everyones_recalls() {
    let mut app = open_brain();
    app.on(overview("caller"));
    brain_effects(&mut app);
    super::super::destinations::brain::intent(
        &mut app,
        BrainIntent::Audience(RecallAudience::Everyone),
    );
    assert!(
        brain_effects(&mut app)
            .iter()
            .any(|e| matches!(e, BrainEffect::Recalls { mine: true, .. }))
    );
    app.on(overview("global"));
    super::super::destinations::brain::intent(
        &mut app,
        BrainIntent::Audience(RecallAudience::Everyone),
    );
    assert!(
        brain_effects(&mut app)
            .iter()
            .any(|e| matches!(e, BrainEffect::Recalls { mine: false, .. }))
    );
}

#[test]
fn words_search_core_and_an_empty_box_lists_again() {
    let mut app = open_brain();
    brain_effects(&mut app);
    app.brain.search = TextEdit::new("net 30");
    super::super::destinations::brain::intent(&mut app, BrainIntent::Search);
    let asked = brain_effects(&mut app);
    assert!(
        asked
            .iter()
            .any(|e| matches!(e, BrainEffect::Search { query, .. } if query == "net 30"))
    );
    assert!(app.brain.searched.is_some());
    app.brain.search = TextEdit::default();
    super::super::destinations::brain::intent(&mut app, BrainIntent::Search);
    let asked = brain_effects(&mut app);
    assert!(app.brain.searched.is_none());
    assert!(asked.iter().any(|e| matches!(e, BrainEffect::Facts { .. })));
}

#[test]
fn recalls_are_grouped_by_day_and_page_on() {
    let mut app = open_brain();
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Activity));
    let generation = app.brain.reads.recalls_asked;
    app.on(Event::Brain(BrainEvent::Recalls {
        generation,
        appending: false,
        result: Ok(json(serde_json::json!({
            "recalls": [{"id": RECALL, "at": Utc::now(), "principal_user_id": "u1",
                         "client": "Claude Code", "tokens": 10, "injected_count": 1, "withheld_count": 2}],
            "next": "c1"
        }))),
    }));
    let model = app.brain.model(true, Utc::now());
    let Load::Ready(days) = &model.recalls else {
        panic!("recalls read")
    };
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].days_ago, 0);
    assert!(model.recalls_more);
    brain_effects(&mut app);
    super::super::destinations::brain::intent(&mut app, BrainIntent::MoreRecalls);
    assert!(
        brain_effects(&mut app)
            .iter()
            .any(|e| matches!(e, BrainEffect::Recalls { after: Some(c), .. } if c == "c1"))
    );
}

#[test]
fn the_graph_is_core_subjects_and_a_node_opens_its_facts() {
    let mut app = open_brain();
    let generation = app.brain.reads.graph_asked;
    app.on(Event::Brain(BrainEvent::Graph {
        generation,
        result: Box::new(Ok(json(serde_json::json!({
        "nodes": [
            {"subject_kind": "client", "subject_id": "acme", "display_name": "Acme", "fact_count": 4, "kinds": ["decision"], "topics": []},
            {"subject_kind": "person", "subject_id": "ada", "fact_count": 1, "kinds": ["preference"], "topics": []}
        ],
        "edges": [{"from": {"kind": "client", "id": "acme"}, "to": {"kind": "person", "id": "ada"},
                   "via_kind": "decision", "via_field": "owner", "fact_id": FACT}],
        "truncated": false
    })))),
    }));
    let model = app.brain.model(true, Utc::now());
    let Load::Ready(graph) = &model.subjects.graph else {
        panic!("graph read")
    };
    assert_eq!(graph.nodes[0].id, "client:acme");
    assert_eq!(graph.nodes[0].label, "Acme");
    assert_eq!(graph.links[0].label, "Owner");
    brain_effects(&mut app);
    super::super::destinations::brain::intent(
        &mut app,
        BrainIntent::Graph(GraphIntent::Select("client:acme".to_owned())),
    );
    assert!(
        brain_effects(&mut app)
            .iter()
            .any(|e| matches!(e, BrainEffect::Subject(s) if s.id == "acme"))
    );
}

fn disputes() -> Event {
    disputes_governed(Some(true))
}

fn disputes_governed(can_govern: Option<bool>) -> Event {
    let mut row = serde_json::json!({"id": DISPUTE, "fact_id": FACT, "fact_statement": "Acme pays net 60",
                  "fact_kind": "decision", "reason": "wrong", "status": "open", "opened_at": Utc::now()});
    if let Some(can_govern) = can_govern {
        row["can_govern"] = serde_json::Value::Bool(can_govern);
    }
    Event::Brain(BrainEvent::Disputes(Ok(json(
        serde_json::json!({ "disputes": [row] }),
    ))))
}

fn resolvable(app: &LiveApp) -> bool {
    let model = app.brain.model(true, Utc::now());
    let Load::Ready(rows) = &model.disputes else {
        panic!("disputes read")
    };
    rows.iter().any(|d| d.can_resolve)
}

#[test]
fn resolve_follows_the_dispute_and_not_the_admin() {
    let mut app = open_brain();
    app.on(overview("global"));
    app.on(disputes_governed(Some(false)));
    assert!(
        !resolvable(&app),
        "an admin who cannot govern the fact is offered no Resolve"
    );
    app.on(overview("caller"));
    app.on(disputes_governed(Some(true)));
    assert!(resolvable(&app), "a non-admin who governs it is");
    app.on(disputes_governed(None));
    assert!(
        !resolvable(&app),
        "an older server without the field offers none"
    );
}

#[test]
fn resolving_a_dispute_sends_the_outcome_and_the_note_then_reads_again() {
    let mut app = open_brain();
    app.on(disputes());
    brain_effects(&mut app);
    let send = super::super::destinations::brain::intent;
    send(
        &mut app,
        BrainIntent::AskResolve(RowRef(DISPUTE.to_owned())),
    );
    if let Some(resolving) = app.brain.resolving.as_mut() {
        resolving.note = TextEdit::new("Confirmed with finance");
    }
    send(&mut app, BrainIntent::Resolve(Resolution::Upheld));
    let asked = brain_effects(&mut app);
    assert!(asked.iter().any(|e| matches!(e, BrainEffect::Resolve { request, .. }
        if request.outcome == DisputeOutcome::Upheld && request.note.as_deref() == Some("Confirmed with finance"))));
    send(&mut app, BrainIntent::Resolve(Resolution::Dismissed));
    assert!(
        brain_effects(&mut app).is_empty(),
        "one resolution in flight"
    );
    app.on(Event::Brain(BrainEvent::Resolved {
        id: json(serde_json::json!(DISPUTE)),
        result: Ok(()),
    }));
    assert!(app.brain.resolving.is_none());
    assert!(
        brain_effects(&mut app)
            .iter()
            .any(|e| matches!(e, BrainEffect::Disputes))
    );
}

#[test]
fn a_refused_resolution_and_a_refused_read_say_so() {
    let mut app = open_brain();
    app.on(disputes());
    let send = super::super::destinations::brain::intent;
    send(
        &mut app,
        BrainIntent::AskResolve(RowRef(DISPUTE.to_owned())),
    );
    send(&mut app, BrainIntent::Resolve(Resolution::Dismissed));
    app.on(Event::Brain(BrainEvent::Resolved {
        id: json(serde_json::json!(DISPUTE)),
        result: Err(BrainFailure::Forbidden),
    }));
    let held = app.brain.resolving.as_ref().map(|r| (r.sending, r.refused));
    assert_eq!(held, Some((None, Some(BrainFailure::Forbidden))));
    app.on(Event::Brain(BrainEvent::Disputes(Err(
        BrainFailure::Forbidden,
    ))));
    let model = app.brain.model(true, Utc::now());
    assert_eq!(model.disputes, Load::Failed(BrainFailure::Forbidden));
}

#[test]
fn a_slow_graph_answer_does_not_overwrite_a_newer_query() {
    let mut app = open_brain();
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Graph));
    let old = app.brain.reads.graph_asked;
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Overview));
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Graph));
    assert!(
        app.brain.reads.graph_asked > old,
        "a new query takes a new generation"
    );
    app.on(Event::Brain(BrainEvent::Graph {
        generation: old,
        result: Box::new(Ok(json(
            serde_json::json!({"nodes": [], "edges": [], "truncated": false}),
        ))),
    }));
    assert!(
        matches!(app.brain.reads.graph, Load::Loading),
        "the stale answer is dropped"
    );
}

#[test]
fn an_old_audience_page_neither_replaces_nor_extends_the_new_list() {
    let mut app = open_brain();
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Activity));
    let old = app.brain.reads.recalls_asked;
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Overview));
    super::super::destinations::brain::intent(&mut app, BrainIntent::Tab(BrainTab::Activity));
    let page = || {
        json(serde_json::json!({
            "recalls": [{"id": RECALL, "at": Utc::now(), "principal_user_id": "u1",
                         "client": "Claude Code", "tokens": 10, "injected_count": 1, "withheld_count": 0}],
            "next": null
        }))
    };
    for appending in [false, true] {
        app.on(Event::Brain(BrainEvent::Recalls {
            generation: old,
            appending,
            result: Ok(page()),
        }));
    }
    assert!(
        matches!(app.brain.reads.recalls, Load::Loading),
        "pages of the old query are dropped"
    );
}
