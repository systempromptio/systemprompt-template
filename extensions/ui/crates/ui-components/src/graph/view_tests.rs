//! The graph drawn: nodes as named buttons inside the box, a press and
//! Return selecting, the keys and buttons zooming, a drag on the ground
//! panning, and the empty line.

use super::{
    EdgeStyle, GraphEdge, GraphHost, GraphIntent, GraphModel, GraphNode, GraphState, GraphView,
    NodeRole,
};
use crate::locale::Locale;
use crate::row_editor::harness::{
    SIZE, click, drag, element, field, focus, key, node, runtime, tokens,
};
use crate::theme::rune::{Cx, El, Key};

#[derive(Default)]
struct State {
    graph: GraphState,
    heard: Vec<GraphIntent>,
    empty: bool,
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
        ],
        edges: vec![
            edge("c", "a", EdgeStyle::Solid),
            edge("d", "b", EdgeStyle::Solid),
            edge("c", "d", EdgeStyle::Dashed),
        ],
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let host = GraphHost::new(
        |s: &mut State| &mut s.graph,
        |s: &mut State, intent| s.heard.push(intent),
    );
    let shown = if s.empty {
        GraphModel::default()
    } else {
        model()
    };
    GraphView::new("brain", "Knowledge", SIZE.into(), host)
        .locale(Locale::Nl)
        .reduced_motion(true)
        .build(tokens(), &shown, &s.graph)
}

#[test]
fn nodes_are_named_buttons_inside_the_box() {
    let rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    for id in ["a", "b", "c", "d"] {
        let name = format!("brain-node-{id}");
        assert_eq!(
            field(node(&tree, &name), "name"),
            Some(format!("Node {id}").as_str())
        );
        let disc = element(&rt, &name).expect("laid out");
        assert!(disc.focusable, "{name} takes focus");
        let [left, top, wide, high] = disc.rect;
        assert!(left >= 0.0 && top >= 0.0 && left + wide <= SIZE.0 && top + high <= SIZE.1);
    }
    assert!(element(&rt, "brain-name-a").is_some(), "a hub is named");
    assert!(
        element(&rt, "brain-name-c").is_some(),
        "a small graph names its leaves too"
    );
}

#[test]
fn a_press_selects_and_a_second_lets_go() {
    let mut rt = runtime(State::default(), view);
    click(&mut rt, "brain-node-c");
    assert_eq!(rt.state.graph.selected.as_deref(), Some("c"));
    assert_eq!(rt.state.heard, [GraphIntent::Select("c".to_owned())]);
    assert!(
        element(&rt, "brain-name-c").is_some(),
        "the chosen leaf is named"
    );
    click(&mut rt, "brain-node-c");
    assert_eq!(rt.state.graph.selected, None);
    assert_eq!(rt.state.heard.last(), Some(&GraphIntent::Clear));
}

#[test]
fn the_keyboard_selects_and_zooms() {
    let mut rt = runtime(State::default(), view);
    focus(&mut rt, "brain-node-a");
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.graph.selected.as_deref(), Some("a"));
    key(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.graph.selected, None, "Space presses too");
    key(&mut rt, Key::Enter);
    key(&mut rt, Key::Text("+".into()));
    assert!(rt.state.graph.zoom > 1.0);
    key(&mut rt, Key::Text("-".into()));
    key(&mut rt, Key::Text("-".into()));
    assert!(rt.state.graph.zoom < 1.0);
    key(&mut rt, Key::Text("0".into()));
    assert!((rt.state.graph.zoom - 1.0).abs() < f32::EPSILON);
    key(&mut rt, Key::Escape);
    assert_eq!(rt.state.graph.selected, None);
    assert_eq!(rt.state.heard.last(), Some(&GraphIntent::Clear));
}

#[test]
fn the_buttons_zoom_and_are_named_in_the_language() {
    let mut rt = runtime(State::default(), view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "brain-zoom-in"), "name"),
        Some("Inzoomen")
    );
    click(&mut rt, "brain-zoom-in");
    assert!(rt.state.graph.zoom > 1.0);
    click(&mut rt, "brain-zoom-out");
    click(&mut rt, "brain-zoom-out");
    assert!(rt.state.graph.zoom < 1.0);
    click(&mut rt, "brain-zoom-reset");
    assert!((rt.state.graph.zoom - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_drag_on_the_ground_pans_and_a_press_there_lets_go() {
    let mut rt = runtime(State::default(), view);
    let before = element(&rt, "brain-node-a").expect("laid out").rect;
    drag(&mut rt, "brain-ground", (40.0, 24.0), true);
    let pan = rt.state.graph.pan;
    assert!(
        (pan[0] - 40.0).abs() < 1.0 && (pan[1] - 24.0).abs() < 1.0,
        "{pan:?}"
    );
    let after = element(&rt, "brain-node-a").expect("laid out").rect;
    assert!((after[0] - before[0] - 40.0).abs() < 1.0, "the node moved");
    click(&mut rt, "brain-node-d");
    assert_eq!(rt.state.graph.selected.as_deref(), Some("d"));
    click(&mut rt, "brain-ground");
    assert_eq!(rt.state.graph.selected, None);
}

#[test]
fn an_empty_graph_says_so() {
    let state = State {
        empty: true,
        ..State::default()
    };
    let rt = runtime(state, view);
    let tree = rt.accessibility_json();
    assert_eq!(
        field(node(&tree, "brain-empty"), "name"),
        Some("Nog geen verbanden om te tekenen")
    );
}
