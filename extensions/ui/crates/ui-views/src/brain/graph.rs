//! The facts as a graph, as the centre draws them: each subject a hub with
//! its facts around it, each topic a node between the subjects whose facts
//! are filed under it, and a dashed line between facts drawn from the same
//! document, session or run.
//!
//! The facts carry no links of their own, so these are the ties the graph
//! draws: what a fact is about, what it is filed under and where it came
//! from. A fact is coloured by its kind. Pressing a fact opens it in the
//! detail; the kit's graph keeps the pan, the zoom and the selection.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::graph::{
    EdgeStyle, GraphEdge, GraphHost, GraphModel, GraphNode, GraphView, NodeRole,
};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::{BrainPage, FactRow};
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent};

pub const BRAIN_GRAPH_KEY: &str = "brain-graph";

const SUBJECT: &str = "subject:";
const TOPIC: &str = "topic:";

// Why: a hub's colour is the first of the series, so the kinds its facts
// are coloured by start at the second and never read as a subject.
const HUB_TONE: usize = 0;
// Why: a pinned fact is drawn larger, as the one the Brain always recalls.
const PINNED_WEIGHT: f32 = 1.5;
// Why: a subject with many facts reads as the larger hub; the kit clamps
// what this can reach.
const HUB_GROWTH: f32 = 0.1;

// Why: the box the graph is laid out in at each size: wider than tall, as
// the centre is, and never wider than the narrowest centre the frame keeps.
const fn extent(size: SizeClass) -> [f32; 2] {
    match size {
        SizeClass::Compact => [340.0, 420.0],
        SizeClass::Regular => [720.0, 520.0],
        SizeClass::Wide => [1040.0, 620.0],
    }
}

fn index<'a>(names: impl Iterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let ordered: BTreeSet<&str> = names.collect();
    ordered
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n, i))
        .collect()
}

fn count(facts: &[FactRow], subject: &str) -> f32 {
    let held = facts.iter().filter(|f| f.subject == subject).count();
    f32::from(u16::try_from(held).unwrap_or(u16::MAX))
}

// Why: the same facts always give the same graph: subjects, kinds and
// topics are taken in name order, never in the order the list arrived.
#[must_use]
pub fn graph_model(facts: &[FactRow]) -> GraphModel {
    let subjects = index(facts.iter().map(|f| f.subject.as_str()));
    let kinds = index(facts.iter().map(|f| f.kind.as_str()));
    let topics = index(
        facts
            .iter()
            .flat_map(|f| f.topics.iter().map(String::as_str)),
    );
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (subject, group) in &subjects {
        nodes.push(GraphNode {
            id: format!("{SUBJECT}{subject}"),
            label: (*subject).to_owned(),
            group: *group,
            role: NodeRole::Hub,
            tone: HUB_TONE,
            weight: count(facts, subject).mul_add(HUB_GROWTH, 1.0),
        });
    }
    for (topic, at) in &topics {
        nodes.push(GraphNode {
            id: format!("{TOPIC}{topic}"),
            label: (*topic).to_owned(),
            group: subjects.len() + at,
            role: NodeRole::Bridge,
            tone: HUB_TONE,
            weight: 1.0,
        });
    }
    let mut last_from: BTreeMap<&str, &str> = BTreeMap::new();
    for fact in facts {
        let id = fact.id.as_str();
        nodes.push(GraphNode {
            id: id.to_owned(),
            label: fact.statement.clone(),
            group: subjects.get(fact.subject.as_str()).copied().unwrap_or(0),
            role: NodeRole::Leaf,
            tone: kinds.get(fact.kind.as_str()).copied().unwrap_or(0) + 1,
            weight: if fact.pinned { PINNED_WEIGHT } else { 1.0 },
        });
        edges.push(GraphEdge {
            from: id.to_owned(),
            to: format!("{SUBJECT}{}", fact.subject),
            style: EdgeStyle::Solid,
        });
        for topic in &fact.topics {
            edges.push(GraphEdge {
                from: id.to_owned(),
                to: format!("{TOPIC}{topic}"),
                style: EdgeStyle::Solid,
            });
        }
        // Why: facts from one source are joined as a chain, each to the one
        // before it, so a long session draws a thread and not a mesh.
        if let Some(source) = fact.source_key.as_deref()
            && let Some(before) = last_from.insert(source, id)
        {
            edges.push(GraphEdge {
                from: before.to_owned(),
                to: id.to_owned(),
                style: EdgeStyle::Dashed,
            });
        }
    }
    GraphModel { nodes, edges }
}

pub(super) fn fact_graph<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    facts: &[FactRow],
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let lens = GraphHost::new(host.graph, move |state: &mut S, intent| {
        send(state, BrainIntent::Graph(intent));
    });
    let view = GraphView::new(
        BRAIN_GRAPH_KEY,
        W::GraphLabel.text(locale),
        extent(size),
        lens,
    )
    .locale(locale)
    .size_class(size)
    .build(t, &graph_model(facts), &page.graph);
    col()
        .key("brain-graph-page")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::meta(t, size, W::GraphHint.text(locale))
                .key("brain-graph-hint")
                .wrap(),
        )
        .child(view)
}
