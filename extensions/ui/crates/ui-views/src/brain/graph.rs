//! The Graph tab: the subjects core links, one node each, sized by how many
//! facts are about it and grouped and coloured by the kind most of them are.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::graph::{
    EdgeStyle, GraphEdge, GraphExtras, GraphHost, GraphModel, GraphNode, GraphView, LayoutKind,
    NodeRole,
};
use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::graph_bar::bar;
use super::graph_side::inspector;
use super::model::{BrainPage, Place, SubjectGraph, SubjectNode};
use super::page::{intro, read_state};
use super::strings::{BrainWords as W, MoreWords as M, count};
use super::{BrainHost, BrainIntent};

pub const BRAIN_GRAPH_KEY: &str = "brain-graph";

const HUB_GROWTH: f32 = 0.03;
const FOLD_AT: usize = 12;
const LOADING_ROWS: usize = 3;
const LEAST_ROWS: f32 = 8.0;
const PANE_ROWS: f32 = 9.0;

const fn extent(size: SizeClass, place: Place) -> [f32; 2] {
    match (place, size) {
        (Place::Pane, _) => [288.0, 360.0],
        (Place::Centre, SizeClass::Compact) => [340.0, 420.0],
        (Place::Centre, SizeClass::Regular) => [540.0, 400.0],
        (Place::Centre, SizeClass::Wide) => [600.0, 540.0],
    }
}

fn degrees(graph: &SubjectGraph) -> BTreeMap<&str, usize> {
    let mut out: BTreeMap<&str, usize> = BTreeMap::new();
    for link in &graph.links {
        *out.entry(link.from.as_str()).or_default() += 1;
        *out.entry(link.to.as_str()).or_default() += 1;
    }
    out
}

fn hubs<'a>(graph: &'a SubjectGraph, groups: &BTreeMap<&str, usize>) -> BTreeMap<usize, &'a str> {
    let links = degrees(graph);
    let mut best: BTreeMap<usize, (&SubjectNode, usize)> = BTreeMap::new();
    for node in &graph.nodes {
        let group = groups
            .get(node.kind().unwrap_or_default())
            .copied()
            .unwrap_or_default();
        let degree = links.get(node.id.as_str()).copied().unwrap_or_default();
        let better = best.get(&group).is_none_or(|(held, held_degree)| {
            (degree, node.facts, std::cmp::Reverse(&node.id))
                > (*held_degree, held.facts, std::cmp::Reverse(&held.id))
        });
        if better {
            best.insert(group, (node, degree));
        }
    }
    best.into_iter()
        .map(|(g, (n, _))| (g, n.id.as_str()))
        .collect()
}

#[must_use]
pub fn graph_model(
    graph: &SubjectGraph,
    name: impl Fn(&str) -> String,
    layout: LayoutKind,
) -> (GraphModel, GraphExtras) {
    let kinds: BTreeSet<&str> = graph
        .nodes
        .iter()
        .map(|n| n.kind().unwrap_or_default())
        .collect();
    let groups: BTreeMap<&str, usize> = kinds.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let hub_of = hubs(graph, &groups);
    let mut sizes: BTreeMap<usize, usize> = BTreeMap::new();
    let mut extras = GraphExtras::default().layout(layout);
    for (kind, group) in &groups {
        let label = name(kind);
        extras = extras.tone(*group, label.clone()).group_name(*group, label);
    }
    let nodes: Vec<GraphNode> = graph
        .nodes
        .iter()
        .map(|node| {
            let group = groups
                .get(node.kind().unwrap_or_default())
                .copied()
                .unwrap_or_default();
            *sizes.entry(group).or_default() += 1;
            let hub = hub_of.get(&group) == Some(&node.id.as_str());
            GraphNode {
                id: node.id.clone(),
                label: node.label.clone(),
                group,
                role: if hub { NodeRole::Hub } else { NodeRole::Leaf },
                tone: group,
                weight: f32::from(u16::try_from(node.facts).unwrap_or(u16::MAX))
                    .mul_add(HUB_GROWTH, 1.0),
            }
        })
        .collect();
    for (group, hub) in &hub_of {
        if sizes.get(group).copied().unwrap_or_default() > FOLD_AT {
            extras = extras.collapsible(*hub);
        }
    }
    let known: BTreeSet<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    for link in &graph.links {
        if link.from == link.to
            || !known.contains(link.from.as_str())
            || !known.contains(link.to.as_str())
            || !seen.insert((link.from.as_str(), link.to.as_str()))
        {
            continue;
        }
        extras = extras.label_edge(&link.from, &link.to, link.label.clone());
        edges.push(GraphEdge {
            from: link.from.clone(),
            to: link.to.clone(),
            style: EdgeStyle::Solid,
        });
    }
    (GraphModel { nodes, edges }, extras)
}

fn drawn_links(graph: &SubjectGraph) -> usize {
    let known: BTreeSet<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
    graph
        .links
        .iter()
        .filter(|l| {
            l.from != l.to && known.contains(l.from.as_str()) && known.contains(l.to.as_str())
        })
        .map(|l| (l.from.as_str(), l.to.as_str()))
        .collect::<BTreeSet<_>>()
        .len()
}

pub(super) fn count_line(graph: &SubjectGraph, locale: Locale) -> String {
    let counted = |one: M, other: M, n: usize| {
        let key = Plural::new(one, other).key(locale, u64::try_from(n).unwrap_or(u64::MAX));
        key.say(locale, &[("count", &count(locale, n))])
    };
    let subjects = counted(M::SubjectsOne, M::SubjectsOther, graph.nodes.len());
    let links = counted(M::LinksOne, M::LinksOther, drawn_links(graph));
    let key = if graph.truncated {
        M::GraphCountCut
    } else {
        M::GraphCount
    };
    key.say(locale, &[("subjects", &subjects), ("links", &links)])
}

fn canvas<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    graph: &SubjectGraph,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let lens = GraphHost::new(host.graph, move |state: &mut S, intent| {
        send(state, BrainIntent::Graph(intent));
    });
    let (model, extras) = graph_model(
        graph,
        |kind| {
            if kind.is_empty() {
                M::Unsorted.text(locale).to_owned()
            } else {
                page.kind_name(kind).to_owned()
            }
        },
        page.subjects.layout,
    );
    let view = GraphView::new(
        BRAIN_GRAPH_KEY,
        W::GraphLabel.text(locale),
        extent(size, page.place),
        lens,
    )
    .locale(locale)
    .size_class(size)
    .extras(extras)
    .fill(
        t.layout.row_tall
            * if page.place == Place::Pane {
                PANE_ROWS
            } else {
                LEAST_ROWS
            },
    )
    .build(t, &model, &page.graph);
    col()
        .key("brain-graph-canvas")
        .grow(1.0)
        .min_w(t.layout.space.none)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.xs)
        .child(
            typography::meta(t, size, count_line(graph, locale))
                .key("brain-graph-count")
                .wrap(),
        )
        .child(view)
}

pub(super) fn inspector_beside(page: &BrainPage, size: SizeClass) -> bool {
    page.place == Place::Centre && !size.is_compact()
}

pub(super) fn graph_fills(page: &BrainPage, size: SizeClass) -> bool {
    page.tab == super::BrainTab::Graph
        && page.place == Place::Centre
        && !size.is_compact()
        && (page.subjects.open.is_none() || inspector_beside(page, size))
}

pub(super) fn graph_tab<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> Vec<El> {
    let mut out = vec![intro(t, "graph-intro", M::GraphIntro.text(locale), size)];
    let loads = matches!(
        page.subjects.graph,
        Load::Ready(_) | Load::Loading | Load::Idle
    );
    if loads {
        out.push(bar(t, page, (size, locale), host));
    }
    if let Some(state) = read_state(
        t,
        BRAIN_GRAPH_KEY,
        &page.subjects.graph,
        (size, locale),
        (LOADING_ROWS, host.send),
    ) {
        out.push(state);
        return out;
    }
    let Load::Ready(graph) = &page.subjects.graph else {
        return out;
    };
    if graph.nodes.is_empty() {
        out.push(
            Empty::new(
                "brain-graph-empty",
                M::GraphEmptyTitle.text(locale),
                M::GraphEmpty.text(locale),
            )
            .build(t, size),
        );
        return out;
    }
    let drawn = canvas(t, page, graph, (size, locale), host);
    let Some(open) = page.subjects.open.as_ref() else {
        out.push(drawn.w_full());
        return out;
    };
    let opened = inspector(t, page, open, (size, locale), host.send);
    let beside = inspector_beside(page, size);
    let area = if beside {
        row()
            .key("brain-graph-page")
            .w_full()
            .grow(1.0)
            .min_h(t.layout.space.none)
            .gap(t.layout.space.md)
            .child(drawn)
            .child(opened.w(t.layout.sidebar_width))
    } else {
        col()
            .key("brain-graph-page")
            .w_full()
            .grow(1.0)
            .min_h(t.layout.space.none)
            .gap(t.layout.space.md)
            .child(drawn.w_full())
            .child(opened.w_full())
    };
    out.push(area);
    out
}
