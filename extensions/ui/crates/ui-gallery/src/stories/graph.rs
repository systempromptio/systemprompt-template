//! The node-link graph over a knowledge base: subjects clustered with their
//! facts, a crowded subject folded behind a count, and the legend.

use systemprompt_ui_components::graph::{
    EdgeStyle, GraphEdge, GraphExtras, GraphHost, GraphModel, GraphNode, GraphView, LayoutKind,
    NodeRole,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Gallery, Story, page};

const BOX: [f32; 2] = [640.0, 400.0];
const SUBJECTS: [(&str, usize); 6] = [
    ("Billing", 48),
    ("Onboarding", 9),
    ("Security review", 14),
    ("Release process", 6),
    ("Customer Acme", 11),
    ("Hiring", 4),
];
const KINDS: [&str; 3] = ["Decision", "Fact", "Preference"];
const TOPICS: [&str; 3] = ["compliance", "pricing", "deploys"];

fn knowledge() -> GraphModel {
    let mut m = GraphModel::default();
    let tie = |from: String, to: String, style| GraphEdge { from, to, style };
    for (group, (subject, facts)) in SUBJECTS.iter().enumerate() {
        let hub = format!("subject:{subject}");
        m.nodes.push(GraphNode {
            id: hub.clone(),
            label: (*subject).to_owned(),
            group,
            role: NodeRole::Hub,
            tone: 0,
            weight: 1.0 + *facts as f32 / 20.0,
        });
        for n in 0..*facts {
            let id = format!("fact:{group}-{n:02}");
            m.nodes.push(GraphNode {
                id: id.clone(),
                label: format!("{} {subject} note number {n}", KINDS[n % KINDS.len()]),
                group,
                role: NodeRole::Leaf,
                tone: 1 + n % KINDS.len(),
                weight: 1.0,
            });
            m.edges.push(tie(id.clone(), hub.clone(), EdgeStyle::Solid));
            if n % 7 == 0 {
                let topic = TOPICS[(group + n) % TOPICS.len()];
                m.edges
                    .push(tie(id.clone(), format!("topic:{topic}"), EdgeStyle::Solid));
            }
            if n > 0 && n % 5 == 0 {
                m.edges.push(tie(
                    id,
                    format!("fact:{group}-{:02}", n - 1),
                    EdgeStyle::Dashed,
                ));
            }
        }
    }
    for (at, topic) in TOPICS.iter().enumerate() {
        m.nodes.push(GraphNode {
            id: format!("topic:{topic}"),
            label: (*topic).to_owned(),
            group: SUBJECTS.len() + at,
            role: NodeRole::Bridge,
            tone: 0,
            weight: 1.0,
        });
    }
    m
}

fn extras(kind: LayoutKind, fold: bool) -> GraphExtras {
    let mut extras = GraphExtras::default()
        .layout(kind)
        .tone(0, "Subject or topic")
        .edge_style(EdgeStyle::Solid, "About or filed under")
        .edge_style(EdgeStyle::Dashed, "Same source");
    for (i, kind) in KINDS.iter().enumerate() {
        extras = extras.tone(i + 1, *kind);
    }
    for (group, (subject, _)) in SUBJECTS.iter().enumerate() {
        extras = extras.group_name(group, *subject);
    }
    if fold {
        extras = extras.collapsible(format!("subject:{}", SUBJECTS[0].0));
    }
    extras.label_edge("fact:0-00", "subject:Billing", "about")
}

fn graph(t: &Tokens, g: &Gallery, kind: LayoutKind, fold: bool) -> El {
    let host = GraphHost::new(|g: &mut Gallery| &mut g.graph, |_: &mut Gallery, _| {});
    page(
        t,
        GraphView::new("graph", "Knowledge", BOX, host)
            .extras(extras(kind, fold))
            .build(t, &knowledge(), &g.graph),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "graph/clustered",
        "Graph, clustered",
        "graph",
        "Six subjects, one with 48 facts, each packed as its own cluster with names placed clear of each other and a legend in the corner.",
        |t, g| graph(t, g, LayoutKind::Clustered, false)
    ),
    story!(
        "graph/folded",
        "Graph, a crowded subject folded",
        "graph",
        "The crowded subject folded behind a count badge that expands it; the rest stay clustered.",
        |t, g| graph(t, g, LayoutKind::Clustered, true)
    ),
    story!(
        "graph/radial",
        "Graph, radial",
        "graph",
        "The same knowledge in the radial layout, for comparison.",
        |t, g| graph(t, g, LayoutKind::Radial, false)
    ),
];
