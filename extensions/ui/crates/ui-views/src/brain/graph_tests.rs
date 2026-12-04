//! The Graph tab's model built from core's subject graph, and the tab drawn.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::graph::{LayoutKind, NodeRole};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_tour::probe::{find, has};

use super::centre_tests::{drawn, drawn_at, page};
use super::graph::count_line;
use super::{
    BRAIN_GRAPH_KEY, BrainLayout, BrainTab, Place, SubjectGraph, SubjectLink, SubjectNode,
    SubjectOpen, graph_model,
};
use crate::transcript::RowRef;

fn node(id: &str, facts: u32, kind: &str) -> SubjectNode {
    SubjectNode {
        id: id.to_owned(),
        label: id.split(':').nth(1).unwrap_or(id).to_owned(),
        facts,
        kinds: vec![kind.to_owned()],
    }
}

fn link(from: &str, to: &str, label: &str) -> SubjectLink {
    SubjectLink {
        from: from.to_owned(),
        to: to.to_owned(),
        label: label.to_owned(),
    }
}

pub(super) fn subjects() -> SubjectGraph {
    SubjectGraph {
        nodes: vec![
            node("client:acme", 6, "decision"),
            node("client:zenith", 2, "decision"),
            node("person:ada", 3, "preference"),
        ],
        links: vec![
            link("client:acme", "person:ada", "Owner"),
            link("client:zenith", "person:ada", "Owner"),
            link("client:acme", "client:acme", "Self"),
            link("client:acme", "client:gone", "Missing"),
        ],
        truncated: false,
    }
}

fn graph_page() -> super::BrainPage {
    let mut shown = page(BrainLayout::Graph);
    shown.subjects.graph = Load::Ready(subjects());
    shown
}

#[test]
fn one_node_per_subject_grouped_by_kind_with_the_most_linked_as_hub() {
    let (model, extras) = graph_model(&subjects(), str::to_owned, LayoutKind::Clustered);
    assert_eq!(model.nodes.len(), 3);
    let at = |id: &str| model.nodes.iter().find(|n| n.id == id).cloned();
    let acme = at("client:acme").expect("acme");
    let zenith = at("client:zenith").expect("zenith");
    let ada = at("person:ada").expect("ada");
    assert_eq!(acme.group, zenith.group, "one kind, one group");
    assert_ne!(acme.group, ada.group);
    assert_eq!(acme.role, NodeRole::Hub, "the most facts breaks the tie");
    assert_eq!(zenith.role, NodeRole::Leaf);
    assert_eq!(ada.role, NodeRole::Hub, "alone in its kind");
    assert!(acme.weight > zenith.weight, "sized by facts");
    assert_eq!(extras.layout, LayoutKind::Clustered);
    assert_eq!(extras.legend.len(), 2, "a legend entry per kind present");
    assert_eq!(
        extras.group_names.get(&acme.group).map(String::as_str),
        Some("decision")
    );
}

#[test]
fn links_are_labelled_and_self_or_dangling_links_dropped() {
    let (model, extras) = graph_model(&subjects(), str::to_owned, LayoutKind::Radial);
    assert_eq!(model.edges.len(), 2);
    assert_eq!(
        extras.edge_label("person:ada", "client:acme"),
        Some("Owner")
    );
    assert_eq!(extras.layout, LayoutKind::Radial);
}

#[test]
fn the_same_graph_in_any_order_gives_the_same_model() {
    let forward = graph_model(&subjects(), str::to_owned, LayoutKind::Clustered).0;
    let mut reversed = subjects();
    reversed.nodes.reverse();
    reversed.links.reverse();
    let backward = graph_model(&reversed, str::to_owned, LayoutKind::Clustered).0;
    let shape = |m: &systemprompt_ui_components::graph::GraphModel| {
        let mut out: Vec<(String, usize, NodeRole)> = m
            .nodes
            .iter()
            .map(|n| (n.id.clone(), n.group, n.role))
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    };
    assert_eq!(shape(&forward), shape(&backward));
}

#[test]
fn the_count_line_says_when_only_the_most_connected_show() {
    let mut graph = subjects();
    assert_eq!(count_line(&graph, Locale::En), "3 subjects, 2 links");
    graph.truncated = true;
    graph.nodes.truncate(1);
    assert_eq!(
        count_line(&graph, Locale::En),
        "1 subject, 0 links; showing the most connected"
    );
}

#[test]
fn the_tab_draws_the_toolbar_canvas_and_count() {
    let rt = drawn(graph_page());
    for key in [
        "graph-intro",
        "graph-bar",
        "graph-find",
        "graph-depth",
        "graph-layout",
        "brain-graph-zoom-reset",
        "brain-graph-count",
        "brain-graph-canvas",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
    assert!(has(&rt, &format!("{BRAIN_GRAPH_KEY}-node-client:acme")));
}

#[test]
fn an_empty_graph_says_where_links_come_from() {
    let mut shown = page(BrainLayout::Graph);
    shown.subjects.graph = Load::Ready(SubjectGraph::default());
    let rt = drawn(shown);
    assert!(has(&rt, "brain-graph-empty"));
    assert!(!has(&rt, "brain-graph-page"));
}

#[test]
fn a_refused_graph_says_so_in_words() {
    let mut shown = page(BrainLayout::Graph);
    shown.subjects.graph = Load::Failed(BrainFailure::Forbidden);
    let rt = drawn(shown);
    assert!(has(&rt, "brain-graph-refused"));
    shown = page(BrainLayout::Graph);
    shown.subjects.graph = Load::Failed(BrainFailure::Unreachable);
    let rt = drawn(shown);
    assert!(has(&rt, "brain-graph-failed"));
    assert!(has(&rt, "brain-graph-retry"));
}

#[test]
fn a_selected_subject_opens_its_facts_beside_the_graph_and_in_the_pane() {
    let mut shown = graph_page();
    shown.subjects.open = Some(SubjectOpen {
        id: RowRef("client:acme".to_owned()),
        label: "Acme".to_owned(),
        facts: Load::Ready(super::centre_tests::facts()),
    });
    let rt = drawn(shown.clone());
    assert!(has(&rt, "subject-inspector"));
    assert!(has(&rt, "subject-fact-a"));
    assert!(has(&rt, "subject-close"));
    assert!(
        has(&rt, "brain-graph-canvas"),
        "the centre keeps the canvas beside it"
    );
    shown.place = Place::Pane;
    let rt = drawn_at(shown, SizeClass::Compact);
    assert!(has(&rt, "subject-inspector"));
    assert_eq!(
        find(&rt, "subject-fact-a").label.as_deref(),
        Some("client:acme fact a")
    );
}

#[test]
fn the_graph_tab_draws_in_the_pane_and_compact() {
    let mut shown = graph_page();
    shown.place = Place::Pane;
    shown.tab = BrainTab::Graph;
    let rt = drawn_at(shown, SizeClass::Compact);
    assert!(has(&rt, "graph-bar"));
    assert!(has(&rt, "brain-graph-canvas"));
}
