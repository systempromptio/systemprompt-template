//! The density and fit rule kinds, each against a passing and a failing
//! hand-built tree. A 60 point row is the broken fixture `row_height` must
//! refuse.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::cell::COMPACT;
use crate::layout::Geometry;

fn at(chain: &[&str], rect: [f32; 4]) -> Geometry {
    Geometry {
        chain: chain.iter().map(|s| (*s).to_owned()).collect(),
        rect,
        visible: rect,
        ..Geometry::default()
    }
}

fn page() -> Vec<Geometry> {
    // Why: a compact page, a list of three 36 point rows and two buttons.
    vec![
        at(&["page"], [0.0, 0.0, 390.0, 844.0]),
        at(&["page", "list"], [0.0, 0.0, 390.0, 200.0]),
        at(&["page", "list", "row0"], [0.0, 0.0, 390.0, 36.0]),
        at(&["page", "list", "row1"], [0.0, 36.0, 390.0, 36.0]),
        at(&["page", "list", "row2"], [0.0, 72.0, 390.0, 36.0]),
        at(&["page", "save"], [16.0, 700.0, 120.0, 44.0]),
        at(&["page", "cancel"], [150.0, 700.0, 120.0, 44.0]),
    ]
}

fn capture(geometry: Vec<Geometry>) -> Capture {
    Capture {
        // JSON: a capture holds the toolkit's tree dump; these rules never read it.
        tree: serde_json::Value::Null,
        busy: BTreeSet::new(),
        elements: BTreeMap::new(),
        geometry,
        viewport: COMPACT,
        focus: vec!["save".to_owned(), "cancel".to_owned()],
        stops: vec![
            vec!["page".to_owned(), "save".to_owned()],
            vec!["page".to_owned(), "cancel".to_owned()],
        ],
        cycled: true,
        focused: None,
        drawn: Vec::new(),
        witness: crate::witness::Witness::default(),
        history: Vec::new(),
    }
}

fn rule(json: &str) -> Rule {
    serde_json::from_str(json).expect("a rule")
}

fn with(edit: impl FnOnce(&mut Vec<Geometry>)) -> Capture {
    let mut geometry = page();
    edit(&mut geometry);
    capture(geometry)
}

#[test]
fn touch_targets_are_44_points_on_a_touch_size_class() {
    let r = rule(r#"{"rule":"min_size","min":44}"#);
    assert!(r.check(&capture(page())).is_ok());
    let small = with(|g| g[5].rect[3] = 30.0);
    assert!(r.check(&small).is_err());
    let mut pointer = small;
    pointer.viewport = (720.0, 480.0);
    assert!(
        r.check(&pointer).is_ok(),
        "a pointer cell is not held to it"
    );
}

#[test]
fn a_60_point_row_fails_the_row_height() {
    let r = rule(r#"{"rule":"row_height","list":"list","min":28,"max":44}"#);
    assert!(r.check(&capture(page())).is_ok());
    assert!(r.check(&with(|g| g[3].rect[3] = 60.0)).is_err());
    assert!(
        rule(r#"{"rule":"row_height","list":"save","min":28,"max":44}"#)
            .check(&capture(page()))
            .is_err(),
        "a list with no rows fails"
    );
}

#[test]
fn rows_visible_counts_whole_rows_in_view() {
    let r = rule(r#"{"rule":"rows_visible","list":"list","min":3}"#);
    assert!(r.check(&capture(page())).is_ok());
    let clipped = with(|g| g[1].visible = [0.0, 0.0, 390.0, 50.0]);
    assert!(r.check(&clipped).is_err());
}

#[test]
fn truncated_text_fails() {
    let r = rule(r#"{"rule":"not_truncated","within":"list"}"#);
    assert!(r.check(&capture(page())).is_ok());
    assert!(r.check(&with(|g| g[2].text_cut = true)).is_err());
    assert!(
        r.check(&with(|g| g[5].text_cut = true)).is_ok(),
        "outside the container"
    );
}

#[test]
fn nothing_scrolls_sideways_or_is_cut_across() {
    let r = rule(r#"{"rule":"no_overflow"}"#);
    assert!(r.check(&capture(page())).is_ok());
    assert!(r.check(&with(|g| g[1].scrolls_x = true)).is_err());
    assert!(r.check(&with(|g| g[6].rect[2] = 300.0)).is_err());
    assert!(r.check(&with(|g| g[2].visible[2] = 200.0)).is_err());
    assert!(
        r.check(&with(|g| g[4].visible[3] = 10.0)).is_ok(),
        "a vertical clip passes"
    );
}

#[test]
fn a_small_round_fill_is_a_status_mark_not_a_primary() {
    use crate::layout::is_status_mark;
    assert!(is_status_mark([0.0, 0.0, 8.0, 8.0], 100.0), "a dot");
    assert!(is_status_mark([0.0, 0.0, 6.0, 6.0], 3.0));
    assert!(
        !is_status_mark([0.0, 0.0, 32.0, 32.0], 100.0),
        "a round button"
    );
    assert!(!is_status_mark([0.0, 0.0, 8.0, 8.0], 0.0), "a square chip");
    assert!(
        !is_status_mark([0.0, 0.0, 0.0, 0.0], 100.0),
        "nothing drawn"
    );
}

#[test]
fn one_accent_filled_element_per_view() {
    let r = rule(r#"{"rule":"one_primary"}"#);
    assert!(r.check(&with(|g| g[5].accent = true)).is_ok());
    let two = with(|g| {
        g[5].accent = true;
        g[6].accent = true;
    });
    assert!(r.check(&two).is_err());
}
