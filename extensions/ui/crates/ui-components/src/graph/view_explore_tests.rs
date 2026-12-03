//! The graph drawn with its extras: the legend, folding, focus, arrows and
//! edge names.

use super::{
    EdgeStyle, FocusDepth, GraphEdge, GraphExtras, GraphHost, GraphIntent, GraphModel, GraphNode,
    GraphState, GraphView, LayoutKind, NodeRole,
};
use crate::locale::Locale;
use crate::row_editor::harness::{SIZE, click, element, field, focus, key, node, runtime, tokens};
use crate::theme::rune::{Cx, El, Key};

#[derive(Default)]
struct State {
    graph: GraphState,
    heard: Vec<GraphIntent>,
}

fn model() -> GraphModel {
    let item = |id: &str, group, role| GraphNode {
        id: id.to_owned(),
        label: format!("Node {id}"),
        group,
        role,
        tone: group,
        weight: 1.0,
    };
    let edge = |from: &str, to: &str, style| GraphEdge {
        from: from.to_owned(),
        to: to.to_owned(),
        style,
    };
    GraphModel {
        nodes: vec![
            item("a", 0, NodeRole::Hub),
            item("b", 1, NodeRole::Hub),
            item("c", 0, NodeRole::Leaf),
            item("d", 1, NodeRole::Leaf),
            item("e", 1, NodeRole::Leaf),
        ],
        edges: vec![
            edge("c", "a", EdgeStyle::Solid),
            edge("d", "b", EdgeStyle::Solid),
            edge("e", "b", EdgeStyle::Solid),
            edge("c", "d", EdgeStyle::Dashed),
        ],
    }
}

fn extras() -> GraphExtras {
    GraphExtras::default()
        .layout(LayoutKind::Clustered)
        .collapsible("b")
        .label_edge("c", "a", "about")
        .tone(0, "Subjects")
        .edge_style(EdgeStyle::Dashed, "Same source")
        .group_name(0, "People")
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let host = GraphHost::new(
        |s: &mut State| &mut s.graph,
        |s: &mut State, intent| s.heard.push(intent),
    );
    GraphView::new("brain", "Knowledge", SIZE.into(), host)
        .locale(Locale::En)
        .reduced_motion(true)
        .extras(extras())
        .build(tokens(), &model(), &s.graph)
}

#[test]
fn the_legend_names_each_entry() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "brain-legend"), "name"), Some("Legend"));
    assert_eq!(
        field(node(&tree, "brain-legend-0"), "name"),
        Some("Subjects, colour")
    );
    assert_eq!(
        field(node(&tree, "brain-legend-1"), "name"),
        Some("Same source, dashed line")
    );
}

#[test]
fn a_node_is_announced_with_its_role_group_and_degree() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "brain-node-c"), "description"),
        Some("Node c: Item in People, 2 connections")
    );
}

#[test]
fn a_collapsed_hub_shows_a_badge_that_expands_it() {
    let mut rt = runtime(State::default(), view);
    assert!(
        element(&rt, "brain-node-d").is_none(),
        "the leaves are folded"
    );
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "brain-badge-b"), "name"),
        Some("Show 2 hidden nodes")
    );
    click(&mut rt, "brain-badge-b");
    assert!(rt.state.graph.is_expanded("b"));
    assert_eq!(rt.state.heard, [GraphIntent::Expand("b".to_owned())]);
    assert!(element(&rt, "brain-node-d").is_some());
    assert!(element(&rt, "brain-badge-b").is_none());
    click(&mut rt, "brain-node-b");
    key(&mut rt, Key::Text("e".into()));
    assert!(!rt.state.graph.is_expanded("b"));
    assert_eq!(
        rt.state.heard.last(),
        Some(&GraphIntent::Collapse("b".to_owned()))
    );
}

#[test]
fn focus_mode_frames_the_neighbourhood_and_escape_clears_it() {
    let mut rt = runtime(State::default(), view);
    focus(&mut rt, "brain-node-a");
    key(&mut rt, Key::Text("f".into()));
    assert_eq!(
        rt.state.graph.spotlight,
        Some(("a".to_owned(), FocusDepth::One))
    );
    assert_eq!(
        rt.state.heard.last(),
        Some(&GraphIntent::Focus("a".to_owned()))
    );
    assert!(
        element(&rt, "brain-unfocus").is_some(),
        "a way back is offered"
    );
    key(&mut rt, Key::Escape);
    assert_eq!(rt.state.graph.spotlight, None);
    assert_eq!(rt.state.heard.last(), Some(&GraphIntent::ClearFocus));
    assert!(element(&rt, "brain-unfocus").is_none());
}

#[test]
fn arrows_move_the_selection_to_a_neighbour() {
    let mut rt = runtime(State::default(), view);
    for arrow in [Key::Left, Key::Right, Key::Up, Key::Down] {
        focus(&mut rt, "brain-node-a");
        key(&mut rt, arrow);
        if rt.state.graph.selected.is_some() {
            break;
        }
    }
    assert_eq!(
        rt.state.graph.selected.as_deref(),
        Some("c"),
        "a's one neighbour"
    );
    assert_eq!(
        rt.state.heard.last(),
        Some(&GraphIntent::Select("c".to_owned()))
    );
}

#[test]
fn an_edge_is_named_while_its_node_is_selected() {
    let mut rt = runtime(State::default(), view);
    assert!(element(&rt, "brain-edge-c~a").is_none());
    click(&mut rt, "brain-node-a");
    assert!(element(&rt, "brain-edge-c~a").is_some());
}

#[test]
fn zero_fits_the_focused_set() {
    let mut rt = runtime(State::default(), view);
    focus(&mut rt, "brain-node-a");
    key(&mut rt, Key::Text("f".into()));
    let framed = (rt.state.graph.pan, rt.state.graph.zoom);
    key(&mut rt, Key::Text("+".into()));
    key(&mut rt, Key::Text("0".into()));
    assert_eq!((rt.state.graph.pan, rt.state.graph.zoom), framed);
}
