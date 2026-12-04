//! The Fluent rules against hand-built frames: durations on the motion
//! tokens, the reading measure (NF-40) and heights by size class.

use super::tests::{capture, d, text};
use super::{check, measure, metrics};
use crate::cell::COMPACT;
use crate::drawn::Drawn;

#[test]
fn a_duration_off_the_tokens_fails_n1_and_one_on_them_passes() {
    let mut got = capture(Vec::new());
    got.witness
        .timed
        .push("\"menu\" enters over 167 ms".to_owned());
    assert!(check(&got).is_ok());
    got.witness
        .off_token
        .push("\"menu\" enters over 120 ms, not a motion token".to_owned());
    assert!(
        check(&got).is_err_and(
            |e| e.to_string().starts_with("N1") && e.to_string().contains("motion tokens")
        )
    );
}

#[test]
fn anything_timed_under_reduced_motion_fails_n1() {
    let mut got = capture(Vec::new());
    got.witness.reduced = true;
    assert!(check(&got).is_ok());
    got.witness
        .timed
        .push("\"menu\" enters over 167 ms".to_owned());
    assert!(check(&got).is_err_and(|e| e.to_string().starts_with("N1")));
}

fn reading(column: [f32; 4], line: f32) -> Vec<Drawn> {
    vec![
        d("page", None, "generic", [0.0, 0.0, 1440.0, 900.0]),
        d("page/reading", Some(0), "generic", column),
        text(
            "page/reading/line",
            1,
            "A long reply",
            [column[0], 40.0, line, 16.0],
        ),
    ]
}

#[test]
fn a_line_past_the_widest_column_or_an_off_centre_column_fails_n4() {
    let centred = [200.0, 0.0, 1040.0, 900.0];
    let mut got = capture(reading(centred, 1000.0));
    got.viewport = (1440.0, 900.0);
    assert!(measure::check(&got).is_ok());
    got.drawn = reading(centred, 1100.0);
    assert!(check(&got).is_err_and(|e| e.to_string().starts_with("N4")));
    got.drawn = reading([180.0, 0.0, 1040.0, 900.0], 1000.0);
    assert!(measure::check(&got).is_err(), "20 points off centre");
    got.viewport = COMPACT;
    assert!(measure::check(&got).is_ok(), "Compact keeps its own column");
}

fn option(key: &str, height: f32) -> Vec<Drawn> {
    vec![
        d("page", None, "listbox", [0.0, 0.0, 800.0, 600.0]),
        Drawn {
            focusable: true,
            ..d(
                &format!("page/{key}"),
                Some(0),
                "option",
                [0.0, 0.0, 300.0, height],
            )
        },
    ]
}

#[test]
fn a_pointer_row_is_at_most_36_and_the_model_pickers_row_40() {
    assert!(metrics::check(&capture(option("session-row", 36.0))).is_ok());
    assert!(metrics::check(&capture(option("session-row", 40.0))).is_err());
    assert!(metrics::check(&capture(option("picker-option-opus", 40.0))).is_ok());
    let tall = capture(option("picker-option-opus", 44.0));
    assert!(check(&tall).is_err_and(|e| e.to_string().starts_with("N9")));
}

fn listed(key: &str, height: f32, two: bool) -> Vec<Drawn> {
    let mut drawn = option(key, height);
    drawn.push(text("page/row/title", 1, "Title", [8.0, 8.0, 200.0, 18.0]));
    if two {
        drawn.push(text("page/row/meta", 1, "Meta", [8.0, 30.0, 200.0, 16.0]));
    }
    drawn
}

#[test]
fn a_two_line_list_row_is_at_most_68_and_a_one_line_row_36() {
    assert!(metrics::check(&capture(listed("rule-deny", 40.0, false))).is_err());
    assert!(metrics::check(&capture(listed("rule-deny", 36.0, false))).is_ok());
    assert!(metrics::check(&capture(listed("decision-1", 68.0, true))).is_ok());
    assert!(metrics::check(&capture(listed("decision-1", 69.0, true))).is_err());
    assert!(metrics::check(&capture(listed("session-row", 68.0, true))).is_err());
}

#[test]
fn a_subtitled_row_is_at_most_44_and_a_one_line_row_stays_at_36() {
    assert!(metrics::check(&capture(listed("session-row", 44.0, true))).is_ok());
    assert!(metrics::check(&capture(listed("session-row", 45.0, true))).is_err());
    assert!(metrics::check(&capture(listed("session-row", 40.0, false))).is_err());
    assert!(metrics::check(&capture(listed("session-row", 36.0, false))).is_ok());
}

#[test]
fn a_chip_beside_the_title_is_not_a_second_line() {
    let mut drawn = option("session-row", 40.0);
    drawn.push(text("page/row/title", 1, "Title", [8.0, 10.0, 200.0, 18.0]));
    drawn.push(text("page/row/chip", 1, "Active", [216.0, 8.0, 60.0, 24.0]));
    assert!(metrics::check(&capture(drawn)).is_err());
}

#[test]
fn a_mark_centred_across_both_lines_keeps_the_row_two_lines() {
    let mut drawn = listed("session-row", 44.0, true);
    drawn.push(text("page/row/lead", 1, "RN", [0.0, 18.0, 8.0, 18.0]));
    assert!(metrics::check(&capture(drawn)).is_ok());
}

#[test]
fn a_request_option_with_a_description_is_a_two_line_row() {
    assert!(metrics::check(&capture(listed("option-c1-allow", 60.0, true))).is_ok());
    assert!(metrics::check(&capture(listed("option-c1-allow", 60.0, false))).is_err());
}

fn compact_stop(role: &str, height: f32) -> crate::capture::Capture {
    let mut got = capture(vec![
        d("page", None, "generic", [0.0, 0.0, 390.0, 844.0]),
        Drawn {
            focusable: true,
            ..d("page/stop", Some(0), role, [0.0, 0.0, 200.0, height])
        },
    ]);
    got.viewport = COMPACT;
    got.stops = vec![vec!["page".to_owned(), "stop".to_owned()]];
    got.geometry = vec![crate::layout::Geometry {
        chain: vec!["page".to_owned(), "stop".to_owned()],
        rect: [0.0, 0.0, 200.0, height],
        visible: [0.0, 0.0, 200.0, height],
        text_size: None,
        text_cut: false,
        scrolls_x: false,
        accent: false,
    }];
    got
}

#[test]
fn a_compact_stop_is_at_least_44_but_a_text_field() {
    assert!(metrics::check(&compact_stop("button", 44.0)).is_ok());
    assert!(metrics::check(&compact_stop("button", 32.0)).is_err());
    assert!(metrics::check(&compact_stop("textbox", 32.0)).is_ok());
}
