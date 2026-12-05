//! The inline artifact states checked on the captured tree, as the
//! expectation files hold the rest: each draws the block under the key the
//! views name, with its head, and the state's own parts at every size class;
//! the count and its list ride in the header.

use systemprompt_ui_tour::Capture;
use systemprompt_ui_tour::cell::{BRAND_SCHEME, Cell};
use systemprompt_ui_views::inline_artifact::{ARTIFACTS_COUNT_KEY, ARTIFACTS_LIST_KEY, INLINE_KEY};

use super::{Screen, TourState, find, states};

const STATES: [&str; 6] = [
    "inline-table",
    "inline-table-sorted",
    "inline-form",
    "inline-chart",
    "inline-count-list",
    "inline-compact",
];

fn state(id: &str) -> &'static TourState {
    find(id).unwrap_or_else(|| panic!("no state {id}"))
}

// Why: the first brand and scheme in every size class, which is what a
// layout that changes with the room can differ in.
fn cells(s: &TourState) -> Vec<Cell> {
    let base = BRAND_SCHEME[0];
    s.cells()
        .into_iter()
        .filter(|c| {
            *c == Cell {
                size: c.size,
                ..base
            }
        })
        .collect()
}

fn drawn(got: &Capture, key: &str) -> bool {
    got.geometry
        .iter()
        .any(|g| g.chain.iter().any(|k| k == key))
}

fn block(id: &str) -> String {
    format!("{INLINE_KEY}-{id}")
}

fn expect(id: &str, wanted: &[String]) {
    let s = state(id);
    for cell in cells(s) {
        let got = s.capture(cell);
        for key in wanted {
            assert!(drawn(&got, key), "{id} at {:?} draws no {key}", cell.size);
        }
    }
}

#[test]
fn every_inline_state_is_registered_on_a_frame() {
    for id in STATES {
        assert!(matches!(state(id).script, Screen::Frame(_)), "{id}");
    }
    assert_eq!(
        states().filter(|s| STATES.contains(&s.id)).count(),
        STATES.len()
    );
}

#[test]
fn a_folded_table_draws_its_head_and_fade() {
    let table = block("art-revenue");
    expect(
        "inline-table",
        &[
            table.clone(),
            format!("{table}-head"),
            format!("{table}-version"),
            format!("{table}-fade"),
        ],
    );
}

#[test]
fn a_sorted_table_marks_its_column_and_has_no_fade() {
    let table = block("art-revenue");
    expect(
        "inline-table-sorted",
        &[table.clone(), format!("{table}-sort-revenue")],
    );
    let s = state("inline-table-sorted");
    for cell in cells(s) {
        let got = s.capture(cell);
        assert!(
            !drawn(&got, &format!("{table}-fade")),
            "an opened table keeps its fade"
        );
    }
}

#[test]
fn a_form_draws_its_fields_and_submit() {
    let form = block("art-seats");
    expect(
        "inline-form",
        &[
            form.clone(),
            format!("{form}-head"),
            format!("{form}-field-team"),
            format!("{form}-submit"),
        ],
    );
}

#[test]
fn a_chart_draws_its_head() {
    let chart = block("art-revenue-chart");
    expect("inline-chart", &[chart.clone(), format!("{chart}-head")]);
}

#[test]
fn the_header_counts_the_artifacts_and_lists_them() {
    expect(
        "inline-count-list",
        &[
            ARTIFACTS_COUNT_KEY.to_owned(),
            format!("{ARTIFACTS_LIST_KEY}-content"),
            format!("{ARTIFACTS_LIST_KEY}-art-revenue"),
        ],
    );
}

#[test]
fn a_phone_width_window_draws_the_block() {
    let table = block("art-revenue");
    expect("inline-compact", &[table.clone(), format!("{table}-head")]);
}
