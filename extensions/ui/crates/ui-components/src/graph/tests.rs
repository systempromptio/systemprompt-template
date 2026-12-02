//! The layout's promises (the same every time, inside the box, nothing on
//! top of anything else, leaves around their hub, a bridge between its
//! clusters) and the state's clamps.

use super::{
    EdgeStyle, GraphEdge, GraphModel, GraphNode, GraphState, NodeRole, ZOOM_MAX, ZOOM_MIN, layout,
    neighbours,
};

const BOX: [f32; 2] = [720.0, 540.0];

fn node(id: &str, group: usize, role: NodeRole) -> GraphNode {
    GraphNode {
        id: id.to_owned(),
        label: id.to_uppercase(),
        group,
        role,
        tone: group,
        weight: 1.0,
    }
}

fn edge(from: &str, to: &str, style: EdgeStyle) -> GraphEdge {
    GraphEdge {
        from: from.to_owned(),
        to: to.to_owned(),
        style,
    }
}

// Why: `hubs` clusters of `leaves` leaves each, every leaf tied to its
// hub, and one bridge tied to the first leaf of the first two clusters.
fn model(hubs: usize, leaves: usize) -> GraphModel {
    let mut m = GraphModel::default();
    for h in 0..hubs {
        m.nodes.push(node(&format!("hub-{h}"), h, NodeRole::Hub));
        for l in 0..leaves {
            let id = format!("leaf-{h}-{l:03}");
            m.edges
                .push(edge(&id, &format!("hub-{h}"), EdgeStyle::Solid));
            m.nodes.push(node(&id, h, NodeRole::Leaf));
        }
    }
    if hubs > 1 && leaves > 0 {
        m.nodes.push(node("topic", 0, NodeRole::Bridge));
        m.edges.push(edge("leaf-0-000", "topic", EdgeStyle::Solid));
        m.edges.push(edge("leaf-1-000", "topic", EdgeStyle::Solid));
        m.edges
            .push(edge("leaf-0-000", "leaf-1-000", EdgeStyle::Dashed));
    }
    m
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_same_model_lays_out_the_same_whatever_its_order() {
    let m = model(4, 12);
    let first = layout(&m, BOX);
    assert_eq!(first, layout(&m, BOX));
    let mut turned = m;
    turned.nodes.reverse();
    turned.edges.reverse();
    assert_eq!(first, layout(&turned, BOX));
}

#[test]
fn every_node_is_placed_inside_the_box() {
    for (hubs, leaves) in [(1, 0), (1, 30), (2, 9), (5, 20), (9, 40)] {
        let m = model(hubs, leaves);
        let placed = layout(&m, BOX);
        assert_eq!(placed.points.len(), m.nodes.len());
        for n in &m.nodes {
            let ([x, y], r) = (placed.point(&n.id).expect("placed"), placed.radius(&n.id));
            assert!(r > 0.0, "{} has a size", n.id);
            assert!(
                x - r >= -0.01
                    && y - r >= -0.01
                    && x + r <= BOX[0] + 0.01
                    && y + r <= BOX[1] + 0.01,
                "{} at {x},{y} radius {r} of {hubs}x{leaves}",
                n.id
            );
        }
    }
}

#[test]
fn no_node_sits_on_another() {
    for (hubs, leaves) in [(1, 40), (2, 9), (3, 25), (6, 12)] {
        let m = model(hubs, leaves);
        let placed = layout(&m, BOX);
        for (i, a) in m.nodes.iter().enumerate() {
            for b in &m.nodes[i + 1..] {
                let gap = apart(
                    placed.point(&a.id).expect("placed"),
                    placed.point(&b.id).expect("placed"),
                );
                let least = placed.radius(&a.id) + placed.radius(&b.id);
                assert!(
                    gap >= least - 0.01,
                    "{} and {} are {gap} apart, under {least}, of {hubs}x{leaves}",
                    a.id,
                    b.id
                );
            }
        }
    }
}

#[test]
fn leaves_orbit_their_own_hub() {
    let m = model(3, 14);
    let placed = layout(&m, BOX);
    let hub = |h: usize| placed.point(&format!("hub-{h}")).expect("hub");
    for n in m.nodes.iter().filter(|n| n.role == NodeRole::Leaf) {
        let at = placed.point(&n.id).expect("leaf");
        let own = apart(at, hub(n.group));
        for other in (0..3).filter(|h| *h != n.group) {
            assert!(own < apart(at, hub(other)), "{} is nearest its hub", n.id);
        }
    }
}

#[test]
fn a_bridge_sits_between_the_clusters_it_joins() {
    let m = model(2, 6);
    let placed = layout(&m, BOX);
    let (a, b) = (
        placed.point("hub-0").expect("hub"),
        placed.point("hub-1").expect("hub"),
    );
    let topic = placed.point("topic").expect("bridge");
    let span = apart(a, b);
    assert!(apart(topic, a) < span && apart(topic, b) < span);
    let centre = [BOX[0] / 2.0, BOX[1] / 2.0];
    assert!(apart(topic, centre) < apart(a, centre));
    assert!(apart(topic, centre) < apart(b, centre));
}

#[test]
fn one_hub_takes_the_centre_and_nothing_lays_out_as_nothing() {
    assert!(layout(&GraphModel::default(), BOX).points.is_empty());
    let placed = layout(&model(1, 0), BOX);
    assert_eq!(placed.point("hub-0"), Some([BOX[0] / 2.0, BOX[1] / 2.0]));
}

#[test]
fn a_crowd_and_a_box_of_no_size_lay_out() {
    let m = model(4, 50);
    assert!(m.nodes.len() > 200);
    for size in [BOX, [0.0, 0.0], [f32::NAN, 40.0], [3.0, 2000.0]] {
        let placed = layout(&m, size);
        assert_eq!(placed.points.len(), m.nodes.len());
        assert!(
            placed
                .points
                .values()
                .all(|p| p[0].is_finite() && p[1].is_finite())
        );
    }
    let mut odd = model(1, 3);
    odd.nodes[1].weight = f32::NAN;
    odd.nodes.push(node("lost", 7, NodeRole::Leaf));
    odd.nodes.push(node("alone", 0, NodeRole::Bridge));
    odd.edges.push(edge("alone", "nowhere", EdgeStyle::Solid));
    assert_eq!(layout(&odd, BOX).points.len(), odd.nodes.len());
}

#[test]
fn zoom_stops_at_its_ends_and_reset_returns() {
    let mut s = GraphState::default();
    for _ in 0..40 {
        s.zoom_in();
    }
    assert!((s.zoom - ZOOM_MAX).abs() < f32::EPSILON);
    for _ in 0..80 {
        s.zoom_out();
    }
    assert!((s.zoom - ZOOM_MIN).abs() < f32::EPSILON);
    s.zoom_by(f32::NAN);
    s.zoom_by(-2.0);
    s.pan_by(f32::INFINITY, 1.0);
    s.pan_by(12.0, -4.0);
    assert_eq!((s.zoom, s.pan), (ZOOM_MIN, [12.0, -4.0]));
    s.reset();
    assert_eq!((s.zoom, s.pan), (1.0, [0.0, 0.0]));
}

#[test]
fn a_second_press_lets_go_and_a_drag_reports_its_travel() {
    let mut s = GraphState::default();
    assert!(s.select("a"));
    assert!(s.select("b"));
    assert!(!s.select("b"));
    assert!(!s.clear_selection());
    s.hover("a", true);
    s.hover("b", true);
    s.hover("a", false);
    assert_eq!(s.focus(), Some("b"));
    s.drag_to(9.0, 9.0);
    assert_eq!(s.pan, [0.0, 0.0], "no drag without a press");
    s.grab();
    s.drag_to(30.0, -10.0);
    assert_eq!(s.release(), [30.0, -10.0]);
    assert_eq!(s.place([0.0, 0.0], [100.0, 100.0]), [30.0, -10.0]);
}

#[test]
fn neighbours_go_both_ways() {
    let m = model(2, 3);
    for a in &m.nodes {
        for b in neighbours(&m, &a.id) {
            assert!(neighbours(&m, &b).contains(&a.id), "{} and {b}", a.id);
        }
        assert!(!neighbours(&m, &a.id).contains(&a.id));
    }
    assert!(neighbours(&m, "topic").contains("leaf-0-000"));
    assert!(neighbours(&m, "leaf-1-000").contains("leaf-0-000"));
    assert!(neighbours(&m, "nobody").is_empty());
}
