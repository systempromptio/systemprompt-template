//! Each native rule against a passing and a failing hand-built frame.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_ui_components::theme::INTERFACE_FAMILIES;

use super::{check, chrome, fonts, loops, metrics, popups, still, surface};
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::drawn::Drawn;
use crate::layout::Geometry;
use crate::rules::{MinSize, Rule};
use crate::witness::Witness;

fn d(path: &str, parent: Option<usize>, role: &str, rect: [f32; 4]) -> Drawn {
    Drawn {
        path: path.to_owned(),
        parent,
        key: Some(path.rsplit('/').next().unwrap_or(path).to_owned()),
        role: role.to_owned(),
        rect,
        ..Drawn::default()
    }
}

fn text(path: &str, parent: usize, t: &str, rect: [f32; 4]) -> Drawn {
    Drawn {
        text: Some(t.to_owned()),
        ..d(path, Some(parent), "text", rect)
    }
}

fn capture(drawn: Vec<Drawn>) -> Capture {
    Capture {
        // JSON: a capture holds the toolkit's tree dump; these rules never read it.
        tree: serde_json::Value::Null,
        busy: BTreeSet::new(),
        elements: BTreeMap::new(),
        geometry: Vec::new(),
        viewport: (800.0, 600.0),
        focus: Vec::new(),
        stops: Vec::new(),
        cycled: false,
        focused: None,
        history: Vec::new(),
        drawn,
        witness: Witness::default(),
    }
}

fn button_with_caps(boxed: bool) -> Vec<Drawn> {
    let cap = |path: &str, parent| Drawn {
        boxed,
        ..d(path, Some(parent), "generic", [80.0, 4.0, 20.0, 18.0])
    };
    vec![
        d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
        d("page/new", Some(0), "button", [0.0, 0.0, 120.0, 28.0]),
        text("page/new/label", 1, "New session", [8.0, 6.0, 70.0, 16.0]),
        d("page/new/hint", Some(1), "generic", [80.0, 4.0, 40.0, 18.0]),
        cap("page/new/hint/c0", 3),
        text("page/new/hint/c0/t", 4, "Ctrl", [80.0, 4.0, 20.0, 18.0]),
        cap("page/new/hint/c1", 3),
        text("page/new/hint/c1/t", 6, "N", [100.0, 4.0, 20.0, 18.0]),
    ]
}

#[test]
fn a_still_frame_passes() {
    assert!(check(&capture(button_with_caps(false))).is_ok());
}

#[test]
fn a_flight_or_a_stagger_fails_n1() {
    let mut got = capture(Vec::new());
    got.witness
        .matched
        .push("row/title to header/title".to_owned());
    assert!(check(&got).is_err_and(|e| e.starts_with("N1")));
    let mut got = capture(Vec::new());
    got.witness
        .staggered
        .push("list enters over 9 frames".to_owned());
    assert!(check(&got).is_err_and(|e| e.starts_with("N1")));
}

#[test]
fn a_rolling_figure_fails_n1() {
    let roll = |clips| {
        vec![
            d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
            Drawn {
                text: Some("42".to_owned()),
                clips,
                ..d("page/count", Some(0), "text", [0.0, 0.0, 20.0, 16.0])
            },
            text("page/count/g0", 1, "4", [0.0, 0.0, 10.0, 16.0]),
            text("page/count/g1", 1, "2", [10.0, 0.0, 10.0, 16.0]),
        ]
    };
    assert!(still::rolling(&roll(true)).is_some());
    assert!(still::rolling(&roll(false)).is_none());
    assert!(check(&capture(roll(true))).is_err_and(|e| e.starts_with("N1")));
}

#[test]
fn a_keycap_inside_a_button_fails_n3_and_passes_in_a_menu() {
    let inside = button_with_caps(true);
    assert!(chrome::keycap_in_control(&inside).is_some());
    assert!(check(&capture(inside)).is_err_and(|e| e.starts_with("N3")));
    let mut menu = button_with_caps(true);
    menu[1].role = "menuitem".to_owned();
    menu.insert(1, d("page/menu", Some(0), "menu", [0.0, 0.0, 200.0, 100.0]));
    for item in &mut menu[2..] {
        item.parent = item.parent.map(|p| p + 1);
    }
    menu[2].parent = Some(1);
    assert!(chrome::keycap_in_control(&menu).is_none());
}

#[test]
fn a_path_in_the_header_fails_n3() {
    assert!(chrome::is_path("/home/me/project"));
    assert!(chrome::is_path("in ~/code/app"));
    assert!(chrome::is_path("C:\\Users\\me"));
    assert!(!chrome::is_path("Fix the failing test"));
    assert!(!chrome::is_path("and/or"));
    let header = vec![
        d("session-header", None, "generic", [0.0, 0.0, 800.0, 40.0]),
        text(
            "session-header/where",
            0,
            "/var/www/app",
            [8.0, 8.0, 200.0, 16.0],
        ),
    ];
    assert!(check(&capture(header)).is_err_and(|e| e.starts_with("N3")));
}

fn picker(second_top: f32, name_top: f32) -> Vec<Drawn> {
    vec![
        d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
        Drawn {
            expanded: Some(true),
            ..d("page/model", Some(0), "button", [10.0, 500.0, 120.0, 28.0])
        },
        Drawn {
            raised: true,
            ..d(
                "page/models",
                Some(0),
                "listbox",
                [10.0, 400.0, 200.0, 96.0],
            )
        },
        d(
            "page/models/a",
            Some(2),
            "option",
            [10.0, 400.0, 200.0, 32.0],
        ),
        d(
            "page/models/b",
            Some(2),
            "option",
            [10.0, second_top, 200.0, 32.0],
        ),
        text(
            "page/models/b/name",
            4,
            "Opus",
            [14.0, name_top, 100.0, 16.0],
        ),
    ]
}

#[test]
fn overlapping_rows_fail_n8() {
    assert!(popups::rows(&picker(432.0, 440.0)).is_ok());
    assert!(popups::rows(&picker(420.0, 428.0)).is_err());
    assert!(
        popups::rows(&picker(432.0, 424.0)).is_err(),
        "a name over the row above"
    );
}

#[test]
fn a_popup_stays_in_the_window_against_its_opener() {
    let viewport = (800.0, 600.0);
    assert!(popups::popups(&picker(432.0, 440.0), viewport).is_ok());
    let mut cut = picker(432.0, 440.0);
    cut[2].rect = [10.0, 530.0, 200.0, 96.0];
    assert!(popups::popups(&cut, viewport).is_err(), "past the bottom");
    let mut adrift = picker(432.0, 440.0);
    adrift[2].rect = [400.0, 100.0, 200.0, 96.0];
    assert!(popups::popups(&adrift, viewport).is_err(), "not anchored");
    let mut covers = picker(432.0, 440.0);
    covers[2].rect = [10.0, 450.0, 200.0, 96.0];
    assert!(
        popups::popups(&covers, viewport).is_err(),
        "over its opener"
    );
    let mut orphan = picker(432.0, 440.0);
    orphan[1].expanded = Some(false);
    assert!(popups::popups(&orphan, viewport).is_err(), "no opener");
}

#[test]
fn interface_text_outside_the_platform_stack_fails_n6() {
    let allowed = fonts::allowed();
    let platform = INTERFACE_FAMILIES[0];
    assert!(fonts::judge(platform, false, &allowed));
    assert!(fonts::judge("DejaVu Sans Mono", false, &allowed));
    assert!(!fonts::judge("Comic Neue", false, &allowed));
    // Why: the brand's embedded face is a fallback for interface text and
    // the face the wordmark is drawn in.
    assert!(!fonts::judge("Open Sans", false, &allowed));
    assert!(fonts::judge("Open Sans", true, &allowed));
    assert!(!fonts::judge("Comic Neue", true, &allowed));
    let page = |key: &str, family: &str| {
        vec![
            d("page", None, "generic", [0.0, 0.0, 800.0, 600.0]),
            Drawn {
                family: Some(family.to_owned()),
                ..text(
                    &format!("page/{key}"),
                    0,
                    "systemprompt",
                    [0.0, 0.0, 90.0, 16.0],
                )
            },
        ]
    };
    assert!(fonts::check(&capture(page("greeting", platform))).is_ok());
    assert!(check(&capture(page("greeting", "Open Sans"))).is_err_and(|e| e.starts_with("N6")));
    assert!(fonts::check(&capture(page("product-name", "Open Sans"))).is_ok());
    assert!(
        check(&capture(page("product-name", "Comic Neue"))).is_err_and(|e| e.starts_with("N6"))
    );
}

fn running(busy: bool, looping: &[&str], reduced: bool) -> Capture {
    let mut drawn = vec![d("session-header", None, "banner", [0.0, 0.0, 800.0, 32.0])];
    if busy {
        drawn.push(d(
            "session-header/run",
            Some(0),
            "status",
            [700.0, 10.0, 8.0, 8.0],
        ));
    }
    let mut got = capture(drawn);
    // Why: a loading placeholder is busy too, and asks for no loop.
    got.busy.insert("transcript-loading".to_owned());
    got.witness.looping = looping.iter().map(|&l| l.to_owned()).collect();
    got.witness.reduced = reduced;
    got
}

#[test]
fn one_loop_runs_while_busy_and_none_when_idle() {
    assert!(loops::check(&running(true, &["header/run"], false)).is_ok());
    assert!(loops::check(&running(false, &[], false)).is_ok());
    assert!(
        loops::check(&running(true, &[], false)).is_err(),
        "busy and still"
    );
    assert!(
        loops::check(&running(true, &["header/run", "composer/stop"], false)).is_err(),
        "two indicators"
    );
    assert!(
        loops::check(&running(false, &["header/run"], false)).is_err(),
        "idle and moving"
    );
    assert!(check(&running(false, &["header/run"], false)).is_err_and(|e| e.starts_with("N1")));
}

#[test]
fn nothing_loops_under_reduced_motion() {
    assert!(loops::check(&running(true, &[], true)).is_ok());
    assert!(loops::check(&running(true, &["header/run"], true)).is_err());
}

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
    assert!(check(&page(44.0, 36.0)).is_err_and(|e| e.starts_with("N9")));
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
    assert!(check(&page(8.0, false)).is_err_and(|e| e.starts_with("N5")));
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
