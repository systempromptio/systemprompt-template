//! The clustered layout, the folded subgraph, focus sets, framing and the
//! label placer, without a window.

use std::collections::BTreeSet;

use super::draw::Scene;
use super::labels::{Ask, Disc, Metrics, Rank, ellipsis, place};
use super::{
    EdgeStyle, FocusDepth, GraphEdge, GraphModel, GraphNode, GraphState, LayoutKind, NodeRole,
    clustered, fit, layout_with, neighbourhood, visible_subgraph,
};

pub(super) const BOX: [f32; 2] = [720.0, 540.0];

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

fn edge(from: &str, to: &str) -> GraphEdge {
    GraphEdge {
        from: from.to_owned(),
        to: to.to_owned(),
        style: EdgeStyle::Solid,
    }
}

pub(super) fn star(hubs: usize, sizes: &[usize]) -> GraphModel {
    let mut m = GraphModel::default();
    for h in 0..hubs {
        let hub = format!("hub-{h}");
        m.nodes.push(node(&hub, h, NodeRole::Hub));
        for l in 0..sizes[h % sizes.len()] {
            let id = format!("leaf-{h}-{l:03}");
            m.edges.push(edge(&id, &hub));
            m.nodes.push(node(&id, h, NodeRole::Leaf));
        }
    }
    m.nodes.push(node("topic", hubs, NodeRole::Bridge));
    m.edges.push(edge("leaf-0-000", "topic"));
    m.edges.push(edge("leaf-1-000", "topic"));
    m
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_clustered_layout_is_the_same_whatever_the_order() {
    let m = star(6, &[50, 4, 12]);
    let mut shuffled = m.clone();
    shuffled.nodes.reverse();
    shuffled.edges.reverse();
    assert_eq!(clustered(&m, BOX), clustered(&shuffled, BOX));
    assert_eq!(
        layout_with(LayoutKind::Clustered, &m, BOX),
        clustered(&m, BOX)
    );
}

#[test]
fn the_clustered_layout_keeps_every_node_inside_and_apart() {
    let m = star(8, &[50, 3, 20, 7]);
    let placed = clustered(&m, BOX);
    assert_eq!(placed.points.len(), m.nodes.len());
    let ids: Vec<&String> = placed.points.keys().collect();
    for (i, a) in ids.iter().enumerate() {
        let (pa, ra) = (placed.points[*a], placed.radius(a));
        assert!(
            pa[0] - ra >= -0.01 && pa[0] + ra <= BOX[0] + 0.01,
            "{a} inside"
        );
        assert!(
            pa[1] - ra >= -0.01 && pa[1] + ra <= BOX[1] + 0.01,
            "{a} inside"
        );
        for b in &ids[i + 1..] {
            let d = apart(pa, placed.points[*b]);
            assert!(d + 0.01 >= ra + placed.radius(b), "{a} and {b} overlap");
        }
    }
}

#[test]
fn a_crowded_hub_becomes_a_compact_cluster() {
    let m = star(3, &[50, 2, 2]);
    let placed = clustered(&m, BOX);
    let hub = placed.points["hub-0"];
    let reach = (0..50)
        .map(|l| apart(hub, placed.points[&format!("leaf-0-{l:03}")]))
        .fold(0.0f32, f32::max);
    let other = placed.points["hub-1"];
    assert!(reach < apart(hub, other), "the cluster keeps to itself");
    assert!(
        reach < BOX[0].min(BOX[1]) / 2.0,
        "and is not a burst across the box"
    );
}

#[test]
fn a_small_change_moves_the_other_clusters_little() {
    let m = star(6, &[10]);
    let mut grown = m.clone();
    grown.nodes.push(node("leaf-5-new", 5, NodeRole::Leaf));
    let (a, b) = (clustered(&m, BOX), clustered(&grown, BOX));
    let moved = apart(a.points["hub-0"], b.points["hub-0"]);
    assert!(moved < BOX[0] / 10.0, "{moved}");
}

#[test]
fn a_collapsed_hub_hides_its_leaves_and_counts_them() {
    let m = star(3, &[5]);
    let folds = BTreeSet::from(["hub-0".to_owned()]);
    let shown = visible_subgraph(&m, &folds, &BTreeSet::new());
    assert_eq!(shown.hidden_under("hub-0"), 5);
    assert!(
        shown
            .model
            .nodes
            .iter()
            .all(|n| !n.id.starts_with("leaf-0-"))
    );
    assert!(
        shown.model.nodes.iter().any(|n| n.id == "topic"),
        "the bridge stays"
    );
    assert!(
        shown
            .model
            .edges
            .iter()
            .any(|e| e.from == "hub-0" && e.to == "topic"),
        "its tie is carried by the hub"
    );
    assert!(shown.model.edges.iter().all(|e| e.from != e.to));
    let open = visible_subgraph(&m, &folds, &folds);
    assert_eq!(open.model, m);
    assert!(open.hidden.is_empty());
}

#[test]
fn a_neighbourhood_reaches_one_or_two_hops() {
    let m = star(2, &[3]);
    let one = neighbourhood(&m, "leaf-0-000", FocusDepth::One);
    assert_eq!(
        one,
        BTreeSet::from(["leaf-0-000", "hub-0", "topic"].map(String::from))
    );
    let two = neighbourhood(&m, "leaf-0-000", FocusDepth::Two);
    assert!(two.contains("leaf-0-001") && two.contains("leaf-1-000"));
    assert!(!two.contains("hub-1"));
}

#[test]
fn fitting_frames_the_set_in_the_middle() {
    let m = star(4, &[6]);
    let placed = super::layout(&m, BOX);
    let set = neighbourhood(&m, "hub-2", FocusDepth::One);
    let mut state = GraphState::default();
    assert!(state.fit_to(&placed, &set, BOX));
    let (pan, zoom) = fit(&placed, &set, BOX).expect("fits");
    assert_eq!((state.pan, state.zoom), (pan, zoom));
    let hub = state.place(placed.points["hub-2"], BOX);
    assert!(apart(hub, [BOX[0] / 2.0, BOX[1] / 2.0]) < BOX[0] / 4.0);
    for id in &set {
        let [x, y] = state.place(placed.points[id], BOX);
        assert!(
            (0.0..=BOX[0]).contains(&x) && (0.0..=BOX[1]).contains(&y),
            "{id}"
        );
    }
    assert!(fit(&placed, &BTreeSet::new(), BOX).is_none());
}

#[test]
fn the_state_tracks_expansion_focus_and_matches() {
    let mut state = GraphState::default();
    assert!(state.toggle_expanded("a") && state.is_expanded("a"));
    assert!(!state.toggle_expanded("a") && !state.is_expanded("a"));
    assert_eq!(state.cycle_focus("a"), Some(FocusDepth::One));
    assert_eq!(state.cycle_focus("a"), Some(FocusDepth::Two));
    assert_eq!(state.cycle_focus("a"), None);
    state.focus_on("b", FocusDepth::One);
    assert!(state.clear_focus() && !state.clear_focus());
    assert_eq!(state.is_match("x"), None);
    state.set_matches(["a".to_owned()]);
    assert_eq!(state.is_match("a"), Some(true));
    assert_eq!(state.is_match("x"), Some(false));
    assert!(state.clear_matches());
}

#[test]
fn the_scene_dims_what_search_and_focus_leave_out() {
    let m = star(2, &[3]);
    let placed = super::layout(&m, BOX);
    let mut state = GraphState::default();
    state.set_matches(["hub-0".to_owned()]);
    let scene = Scene::new(&m, &placed, &state, BOX);
    assert!(scene.opacity("hub-0") > scene.opacity("hub-1"));
    state.clear_matches();
    state.focus_on("hub-1", FocusDepth::One);
    let scene = Scene::new(&m, &placed, &state, BOX);
    assert!(scene.spotted("leaf-1-002") && !scene.spotted("hub-0"));
    assert!(scene.opacity("leaf-1-002") > scene.opacity("hub-0"));
}

pub(super) fn metrics() -> Metrics {
    Metrics {
        glyph: 7.0,
        line: 16.0,
        gap: 2.0,
        budget: 12,
    }
}

pub(super) fn ask(id: &str, at: [f32; 2], rank: Rank) -> Ask {
    Ask {
        id: id.to_owned(),
        text: format!("label for {id}"),
        at,
        radius: 6.0,
        rank,
        weight: 1.0,
    }
}

#[test]
fn visible_labels_never_overlap_nor_leave_the_box() {
    let model = star(5, &[40, 8]);
    let placed = clustered(&model, BOX);
    let asks: Vec<Ask> = placed
        .points
        .iter()
        .map(|(id, at)| {
            ask(
                id,
                *at,
                if id.starts_with("hub") {
                    Rank::Hub
                } else {
                    Rank::Leaf
                },
            )
        })
        .collect();
    let discs: Vec<Disc<'_>> = placed
        .points
        .iter()
        .map(|(id, at)| Disc {
            id,
            at: *at,
            radius: placed.radius(id),
        })
        .collect();
    let spots = place(asks, (&discs, &[]), &metrics(), BOX);
    assert!(spots.iter().any(|s| s.rank == Rank::Hub));
    for (i, a) in spots.iter().enumerate() {
        let [x, y, w, h] = a.rect;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= BOX[0] + 0.01 && y + h <= BOX[1] + 0.01);
        for b in &spots[i + 1..] {
            let [bx, by, bw, bh] = b.rect;
            let clear = x + w <= bx || bx + bw <= x || y + h <= by || by + bh <= y;
            assert!(clear, "{} and {} overlap", a.id, b.id);
        }
    }
}

#[test]
fn the_higher_priority_label_wins_a_clash() {
    let spots = place(
        vec![
            ask("leaf", [100.0, 100.0], Rank::Leaf),
            ask("chosen", [101.0, 101.0], Rank::Selected),
        ],
        (&[], &[]),
        &metrics(),
        BOX,
    );
    assert_eq!(spots[0].id, "chosen");
    let corner = place(
        vec![ask("edge", [BOX[0], BOX[1]], Rank::Hub)],
        (&[], &[]),
        &metrics(),
        BOX,
    );
    let [x, y, w, h] = corner[0].rect;
    assert!(x + w <= BOX[0] && y + h <= BOX[1], "flipped or clamped in");
}

#[test]
fn a_long_label_is_cut_to_its_budget() {
    assert_eq!(ellipsis("short", 12), "short");
    let cut = ellipsis("a very long subject name indeed", 12);
    assert!(cut.ends_with('\u{2026}') && cut.chars().count() <= 12);
}
