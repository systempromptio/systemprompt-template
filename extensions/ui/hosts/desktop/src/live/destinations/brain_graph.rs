//! The Graph tab's controls: what to read of core's subject graph, which
//! subject is open beside it, and what the searches mark.

use systemprompt_device_members::brain::GraphQuery;
use systemprompt_harness::client::screen::brain::{FactFilter, Load};
use systemprompt_identifiers::{FactKindId, TopicId};
use systemprompt_models::brain::SubjectKey;
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::components::graph::{FocusDepth, GraphIntent};

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainState, SubjectFacts};
use super::brain_views::read_graph;

const fn hops(depth: FocusDepth) -> u8 {
    match depth {
        FocusDepth::One => 1,
        FocusDepth::Two => 2,
    }
}

pub(super) fn graph_query(state: &BrainState, subject: Option<SubjectKey>) -> GraphQuery {
    let panel = &state.panel;
    GraphQuery {
        depth: subject.as_ref().map(|_| hops(panel.depth)),
        subject,
        kind: panel
            .kind
            .as_deref()
            .and_then(|k| FactKindId::try_new(k).ok()),
        topic: panel
            .topic
            .as_deref()
            .and_then(|t| TopicId::try_new(t).ok()),
        ..GraphQuery::default()
    }
}

fn subject_of(id: &str) -> Option<SubjectKey> {
    FactFilter::parse_subject(id).ok().flatten()
}

fn term(state: &BrainState) -> String {
    let find = state.find.text.trim();
    let words = if find.is_empty() {
        state.search.text.trim()
    } else {
        find
    };
    words.to_lowercase()
}

pub(super) fn matching(state: &BrainState) -> Vec<String> {
    let words = term(state);
    let Some(graph) = state.reads.graph.ready().filter(|_| !words.is_empty()) else {
        return Vec::new();
    };
    graph
        .nodes
        .iter()
        .filter(|n| {
            let name = n.display_name.as_deref().unwrap_or(&n.subject_id);
            name.to_lowercase().contains(&words)
                || format!("{}:{}", n.subject_kind, n.subject_id).contains(&words)
        })
        .map(|n| format!("{}:{}", n.subject_kind, n.subject_id))
        .collect()
}

pub(super) fn mark_matches(app: &mut LiveApp) {
    if term(&app.brain).is_empty() {
        app.brain.graph.clear_matches();
        return;
    }
    let hits = matching(&app.brain);
    app.brain.graph.set_matches(hits);
}

fn requery(app: &mut LiveApp, subject: SubjectKey) {
    let query = graph_query(&app.brain, Some(subject));
    super::brain_views::ask_graph(app, query);
}

fn open_subject(app: &mut LiveApp, id: &str) {
    let Some(subject) = subject_of(id) else {
        return;
    };
    let label = app
        .brain
        .reads
        .graph
        .ready()
        .and_then(|g| {
            g.nodes
                .iter()
                .find(|n| n.subject_kind == subject.kind && n.subject_id == subject.id)
        })
        .and_then(|n| n.display_name.clone())
        .unwrap_or_else(|| subject.id.clone());
    app.brain.reads.subject = Some(SubjectFacts {
        subject: subject.clone(),
        label,
        facts: Load::Loading,
    });
    app.push(Effect::Brain(BrainEffect::Subject(subject)));
}

fn find(app: &mut LiveApp) {
    mark_matches(app);
    let hits = matching(&app.brain);
    let depth = app.brain.panel.depth;
    if let Some(first) = hits.first() {
        app.brain.graph.focus_on(first, depth);
        return;
    }
    let typed = app.brain.find.text.trim().to_owned();
    if let Some(subject) = subject_of(&typed) {
        requery(app, subject);
    }
}

fn focus(app: &mut LiveApp, id: &str) {
    let truncated = app.brain.reads.graph.ready().is_some_and(|g| g.truncated);
    if truncated && let Some(subject) = subject_of(id) {
        requery(app, subject);
    }
}

fn toggled(held: Option<&String>, picked: String) -> Option<String> {
    if held == Some(&picked) {
        None
    } else {
        Some(picked)
    }
}

fn kit(app: &mut LiveApp, intent: GraphIntent) {
    match intent {
        GraphIntent::Select(id) => open_subject(app, &id),
        GraphIntent::Clear => app.brain.reads.subject = None,
        GraphIntent::Focus(id) => focus(app, &id),
        GraphIntent::Expand(_) | GraphIntent::Collapse(_) | GraphIntent::ClearFocus => {},
    }
}

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::Graph(intent) => kit(app, intent),
        BrainIntent::GraphPick(picking) => app.brain.panel.picking = picking,
        BrainIntent::GraphKind(kind) => {
            app.brain.panel.picking = None;
            app.brain.panel.kind = toggled(app.brain.panel.kind.as_ref(), kind.0);
            read_graph(app);
        },
        BrainIntent::GraphTopic(topic) => {
            app.brain.panel.picking = None;
            app.brain.panel.topic = toggled(app.brain.panel.topic.as_ref(), topic.0);
            read_graph(app);
        },
        BrainIntent::GraphDepth(depth) => {
            app.brain.panel.depth = depth;
            let held = app.brain.graph.spotlight.as_ref().map(|(id, _)| id.clone());
            if let Some(id) = held {
                app.brain.graph.focus_on(&id, depth);
                focus(app, &id);
            }
        },
        BrainIntent::GraphLayout(layout) => {
            app.brain.panel.layout = layout;
            app.brain.graph.reset();
        },
        BrainIntent::GraphFind => find(app),
        BrainIntent::GraphFit => app.brain.graph.reset(),
        BrainIntent::CloseSubject => {
            app.brain.reads.subject = None;
            app.brain.graph.clear_selection();
        },
        _ => {},
    }
}
