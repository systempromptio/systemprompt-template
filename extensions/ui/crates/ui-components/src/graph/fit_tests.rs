//! The graph framed in its box and its names kept off the edges.

use super::cluster::clustered;
use super::draw::Scene;
use super::explore_tests::{BOX, ask, metrics, star};
use super::framing::framed;
use super::labels::{Ask, Disc, Rank, crosses, place};
use super::{EdgeStyle, GraphEdge, GraphModel, GraphNode, GraphState, NodeRole};

fn brain_eleven() -> GraphModel {
    let n = |id: &str, label: &str, group: usize, hub: bool, facts: f32| GraphNode {
        id: id.to_owned(),
        label: label.to_owned(),
        group,
        role: if hub { NodeRole::Hub } else { NodeRole::Leaf },
        tone: group,
        weight: facts.mul_add(0.03, 1.0),
    };
    let e = |from: &str, to: &str| GraphEdge {
        from: from.to_owned(),
        to: to.to_owned(),
        style: EdgeStyle::Solid,
    };
    GraphModel {
        nodes: vec![
            n("client:acme", "Acme", 0, true, 14.0),
            n("client:zenith", "Zenith", 0, false, 6.0),
            n("client:northwind", "Northwind", 0, false, 4.0),
            n("client:globex", "Globex", 0, false, 3.0),
            n("client:initech", "Initech", 0, false, 2.0),
            n("person:dana", "Dana Whitfield", 1, true, 9.0),
            n("person:ada", "Ada Okafor", 1, false, 5.0),
            n("person:priya", "Priya Raman", 1, false, 4.0),
            n("person:tom", "Tom Berg", 1, false, 2.0),
            n("tier:enterprise", "Enterprise tier", 2, true, 7.0),
            n("tier:team", "Team tier", 2, false, 3.0),
        ],
        edges: vec![
            e("client:acme", "person:dana"),
            e("client:acme", "tier:enterprise"),
            e("client:zenith", "person:dana"),
            e("client:zenith", "tier:team"),
            e("client:northwind", "person:priya"),
            e("client:globex", "person:ada"),
            e("client:initech", "person:tom"),
            e("person:ada", "person:dana"),
            e("client:globex", "tier:enterprise"),
        ],
    }
}

#[test]
fn the_brain_graph_keeps_every_name_off_every_edge_and_fills_its_box() {
    let m = metrics();
    for room in [[1000.0, 620.0], [620.0, 560.0], [300.0, 420.0]] {
        let model = brain_eleven();
        let placed = framed(clustered(&model, room), room, (20.0, m.line));
        let state = GraphState::default();
        let scene = Scene::new(&model, &placed, &state, room);
        let discs: Vec<Disc<'_>> = scene
            .at
            .iter()
            .map(|(id, &(at, radius))| Disc { id, at, radius })
            .collect();
        let segments: Vec<([f32; 2], [f32; 2])> = model
            .edges
            .iter()
            .filter_map(|e| {
                Some((
                    scene.at.get(e.from.as_str())?.0,
                    scene.at.get(e.to.as_str())?.0,
                ))
            })
            .collect();
        let asks: Vec<Ask> = model
            .nodes
            .iter()
            .map(|node| {
                let (at, radius) = scene.at[node.id.as_str()];
                Ask {
                    id: node.id.clone(),
                    text: node.label.clone(),
                    at,
                    radius,
                    rank: if node.role == NodeRole::Hub {
                        Rank::Hub
                    } else {
                        Rank::Leaf
                    },
                    weight: node.weight,
                }
            })
            .collect();
        let spots = place(asks, (&discs, &segments), &m, room);
        for spot in &spots {
            let struck: Vec<_> = segments
                .iter()
                .filter(|s| crosses(spot.rect, **s))
                .collect();
            let backed = spot.plate && room[0] < 600.0;
            assert!(
                struck.is_empty() || backed,
                "{room:?}: {} at {:?} lies on {struck:?}",
                spot.id,
                spot.rect
            );
            let (at, radius) = scene.at[spot.id.as_str()];
            let [x, y, w, h] = spot.rect;
            let gap = (at[0].clamp(x, x + w) - at[0]).hypot(at[1].clamp(y, y + h) - at[1]);
            assert!(
                gap <= radius + m.gap + m.line + 1.0,
                "{room:?}: {} drifts {gap} from its node",
                spot.id
            );
        }
        for hub in ["client:acme", "person:dana", "tier:enterprise"] {
            assert!(
                spots.iter().any(|s| s.id == hub),
                "{room:?}: hub {hub} unnamed"
            );
        }
        let ys: Vec<f32> = placed.points.values().map(|p| p[1]).collect();
        let high = ys.iter().copied().fold(f32::MIN, f32::max)
            - ys.iter().copied().fold(f32::MAX, f32::min);
        let share = if room[0] >= 600.0 { 0.45 } else { 0.35 };
        assert!(
            high >= room[1] * share,
            "{room:?}: nodes span only {high} of the height"
        );
    }
}

#[test]
fn a_hub_name_moves_off_an_edge_that_crosses_its_first_spot() {
    let at = [200.0, 200.0];
    let below = ([150.0, 220.0], [250.0, 220.0]);
    let spots = place(
        vec![ask("hub", at, Rank::Hub)],
        (&[], &[below]),
        &metrics(),
        BOX,
    );
    let [x, y, w, h] = spots[0].rect;
    let crossed = (y..y + h).contains(&220.0) && x < 250.0 && x + w > 150.0;
    assert!(!crossed, "{:?}", spots[0].rect);
}

#[test]
fn a_framed_layout_fills_its_box_with_a_margin() {
    let m = star(3, &[4, 4, 4]);
    let placed = super::framing::framed(clustered(&m, BOX), BOX, (20.0, 10.0));
    let xs: Vec<f32> = placed.points.values().map(|p| p[0]).collect();
    let ys: Vec<f32> = placed.points.values().map(|p| p[1]).collect();
    let (min_x, max_x) = (
        xs.iter().copied().fold(f32::MAX, f32::min),
        xs.iter().copied().fold(f32::MIN, f32::max),
    );
    let (min_y, max_y) = (
        ys.iter().copied().fold(f32::MAX, f32::min),
        ys.iter().copied().fold(f32::MIN, f32::max),
    );
    assert!(min_x >= 0.0 && max_x <= BOX[0] && min_y >= 0.0 && max_y <= BOX[1]);
    let centre = [f32::midpoint(min_x, max_x), f32::midpoint(min_y, max_y)];
    assert!((centre[0] - BOX[0] / 2.0).abs() < BOX[0] / 4.0);
    assert!(
        (centre[1] - BOX[1] / 2.0).abs() < BOX[1] / 3.0,
        "not left in the lower half"
    );
}

#[test]
fn a_focused_neighbourhood_is_framed_to_fill_the_box() {
    let model = brain_eleven();
    let room = [620.0, 480.0];
    let keep = super::neighbourhood(&model, "client:acme", super::FocusDepth::One);
    let placed = framed(clustered(&model, room), room, (20.0, 16.0));
    let (pan, zoom) = super::fit(&placed, &keep, room).unwrap_or_else(|| panic!("a fit"));
    let state = GraphState {
        pan,
        zoom,
        ..GraphState::default()
    };
    let xs: Vec<f32> = keep
        .iter()
        .filter_map(|id| placed.point(id))
        .map(|p| state.place(p, room)[0])
        .collect();
    assert!(
        xs.iter().all(|x| (0.0..=room[0]).contains(x)),
        "focused nodes stay inside"
    );
    let wide =
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        wide >= room[0] * 0.5,
        "the neighbourhood spans {wide} of {}",
        room[0]
    );
}
