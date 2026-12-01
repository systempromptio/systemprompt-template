//! The frame flows' checks the rule kinds cannot state: Tab follows the
//! reading order: down each column, the sidebar before the main column, on
//! the home page and over an open session.

use systemprompt_ui_tour::Capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;

use super::find;

fn capture(id: &str) -> Capture {
    find(id)
        .unwrap_or_else(|| panic!("no state {id}"))
        .capture(BRAND_SCHEME[0])
}

fn rect(got: &Capture, chain: &[String]) -> [f32; 4] {
    got.geometry
        .iter()
        .find(|g| g.chain == chain)
        .map_or_else(|| panic!("no geometry for {chain:?}"), |g| g.rect)
}

// Why: the parts of the window in reading order. The transcript opens at
// its end, so its earlier rows are above the view until Tab scrolls them in,
// and their boxes cannot be ordered; over a session the stops are held to
// the order of the parts that hold them instead. The sidebar's divider
// is read after the sidebar, before the conversation.
const PARTS: [&str; 5] = [
    "titlebar",
    "sidebar",
    "divider-sidebar",
    "transcript",
    "composer",
];

fn part(chain: &[String]) -> usize {
    PARTS
        .iter()
        .position(|p| chain.iter().any(|k| k == p))
        .unwrap_or(PARTS.len())
}

#[test]
fn tab_walks_a_session_part_by_part() {
    let got = capture("tab-session");
    let parts: Vec<usize> = got.stops.iter().map(|c| part(c)).collect();
    assert!(
        parts.windows(2).all(|w| w[0] <= w[1]),
        "Tab leaves a part and comes back: {:?}",
        got.focus
    );
    assert!(
        parts.contains(&3),
        "Tab reaches the transcript: {:?}",
        got.focus
    );
}

#[test]
fn tab_follows_the_reading_order() {
    let got = capture("tab-order");
    assert!(got.stops.len() > 4, "{:?}", got.focus);
    let rects: Vec<[f32; 4]> = got.stops.iter().map(|c| rect(&got, c)).collect();
    for (i, pair) in rects.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let same_line = (a[1] - b[1]).abs() < a[3].min(b[3]) / 2.0;
        // Why: the sidebar is a column of its own, read top to bottom before
        // the main column beside it, so a step into a later column may go up.
        let next_column = b[0] >= a[0] + a[2];
        let ordered = next_column || if same_line { a[0] <= b[0] } else { a[1] < b[1] };
        assert!(
            ordered,
            "Tab goes from {} to {} against the reading order",
            got.focus[i],
            got.focus[i + 1]
        );
    }
}
