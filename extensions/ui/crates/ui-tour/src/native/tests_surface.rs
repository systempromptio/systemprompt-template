//! The size-class, surface and run rules against a passing and a failing
//! hand-built frame.

use super::tests::{capture, d, text};
use super::{check, loops, metrics, surface};
use crate::cell::COMPACT;
use crate::drawn::Drawn;
use crate::layout::Geometry;
use crate::rules::{MinSize, Rule};

fn pressable(path: &str, role: &str, h: f32) -> Drawn {
    Drawn {
        focusable: true,
        ..d(path, Some(0), role, [0.0, 0.0, 200.0, h])
    }
}

#[test]
fn a_pointer_size_class_keeps_rows_and_bars_compact() {
    let page = |row: f32, bar: f32| {
        capture(vec![
            d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
            pressable("page/new", "button", 28.0),
            pressable("page/session", "listitem", row),
            d("page/titlebar", Some(0), "generic", [0.0, 0.0, 800.0, bar]),
        ])
    };
    assert!(metrics::check(&page(32.0, 36.0)).is_ok());
    assert!(
        metrics::check(&page(44.0, 36.0)).is_err(),
        "a row forced to 44"
    );
    assert!(metrics::check(&page(32.0, 48.0)).is_err(), "a tall bar");
    assert!(check(&page(44.0, 36.0)).is_err_and(|e| e.to_string().starts_with("N9")));
}

#[test]
fn a_touch_size_class_is_left_to_min_size() {
    let mut got = capture(vec![
        d("page", None, "generic", [0.0, 0.0, 390.0, 844.0]),
        pressable("page/send", "button", 22.0),
    ]);
    got.viewport = COMPACT;
    assert!(metrics::check(&got).is_ok());
}

#[test]
fn a_bordered_rounded_main_card_fails_n5() {
    let page = |radius: f32, raised: bool| {
        capture(vec![
            d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
            Drawn {
                bordered: true,
                radius,
                raised,
                ..d("page/main", Some(0), "generic", [240.0, 8.0, 552.0, 584.0])
            },
        ])
    };
    assert!(surface::main_card(&page(0.0, false)).is_none());
    assert!(
        surface::main_card(&page(8.0, true)).is_none(),
        "a raised layer"
    );
    assert!(surface::main_card(&page(8.0, false)).is_some());
    assert!(check(&page(8.0, false)).is_err_and(|e| e.to_string().starts_with("N5")));
}

#[test]
fn a_button_with_an_outline_fails_n5() {
    let page = |outlined: bool, focus_ring: bool| {
        capture(vec![
            d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
            Drawn {
                bordered: true,
                outlined,
                focus_ring,
                ..d("page/retry", Some(0), "button", [0.0, 0.0, 80.0, 28.0])
            },
        ])
    };
    assert!(
        surface::outlined_button(&page(false, false)).is_none(),
        "an edge in its fill"
    );
    assert!(
        surface::outlined_button(&page(true, true)).is_none(),
        "the keyboard ring"
    );
    assert!(surface::outlined_button(&page(true, false)).is_some());
}

#[test]
fn a_stop_button_is_a_run_and_a_loading_placeholder_is_not() {
    let stop = vec![
        d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
        d("page/send", Some(0), "button", [700.0, 560.0, 60.0, 28.0]),
        text("page/send/label", 1, "Stop", [708.0, 566.0, 30.0, 16.0]),
    ];
    assert!(loops::run_in_flight(&stop));
    let loading = vec![
        d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
        d(
            "page/transcript-loading",
            Some(0),
            "generic",
            [0.0, 0.0, 800.0, 400.0],
        ),
    ];
    assert!(!loops::run_in_flight(&loading));
}

#[test]
fn an_inline_link_in_prose_is_exempt_from_the_touch_minimum() {
    let chain = |keys: &[&str]| keys.iter().map(|&k| k.to_owned()).collect::<Vec<String>>();
    let phone = |role: &str| {
        let link = chain(&["reply-md", "b3", "guide"]);
        let mut got = capture(vec![
            d("reply-md", None, "generic", [0.0, 0.0, 390.0, 200.0]),
            d("reply-md/b3", Some(0), "paragraph", [0.0, 0.0, 390.0, 40.0]),
            Drawn {
                focusable: true,
                ..d("reply-md/b3/guide", Some(1), role, [0.0, 0.0, 66.0, 23.0])
            },
        ]);
        got.viewport = COMPACT;
        got.geometry = vec![Geometry {
            chain: link.clone(),
            rect: [0.0, 0.0, 66.0, 23.0],
            ..Geometry::default()
        }];
        got.stops = vec![link];
        got
    };
    let rule = Rule::MinSize(MinSize {
        within: None,
        min: 44,
    });
    assert!(rule.check(&phone("link")).is_ok());
    assert!(rule.check(&phone("button")).is_err());
}
