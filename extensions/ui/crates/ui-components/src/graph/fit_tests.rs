//! The graph framed in its box and its names kept off the edges.

use super::cluster::clustered;
use super::explore_tests::{BOX, ask, metrics, star};
use super::labels::{Rank, place};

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
    let (min_x, max_x) = (xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max));
    let (min_y, max_y) = (ys.iter().copied().fold(f32::MAX, f32::min), ys.iter().copied().fold(f32::MIN, f32::max));
    assert!(min_x >= 0.0 && max_x <= BOX[0] && min_y >= 0.0 && max_y <= BOX[1]);
    let centre = [f32::midpoint(min_x, max_x), f32::midpoint(min_y, max_y)];
    assert!((centre[0] - BOX[0] / 2.0).abs() < BOX[0] / 4.0);
    assert!((centre[1] - BOX[1] / 2.0).abs() < BOX[1] / 3.0, "not left in the lower half");
}
