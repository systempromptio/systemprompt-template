//! Ports of dynwork `test/drive/frames.test.ts`, `watch.test.ts` and the
//! policy cases of `views/drive/viewer.test.ts`.

use super::pane::{Bounds, Frame, Refused, Request, Seen, WebPane};
use super::policy::{self, FARTHEST, FRAME_NAME, MAX_MARKS, Scripts};
use super::report::{self, Mark, Report};

#[test]
fn each_frame_has_a_name_of_its_own_and_every_one_is_guarded() {
    assert!(policy::is_viewer(FRAME_NAME));
    assert!(policy::is_viewer(&format!("{FRAME_NAME}:12")));
    assert!(!policy::is_viewer(&format!("{FRAME_NAME}-12")));
    assert!(!policy::is_viewer("preview"));
    assert!(!policy::allows(
        &format!("{FRAME_NAME}:3"),
        false,
        "https://evil.example/",
        false
    ));
}

#[test]
fn a_viewer_frame_stays_on_its_document() {
    assert!(policy::allows(FRAME_NAME, false, "about:srcdoc", false));
    assert!(policy::allows(FRAME_NAME, false, "about:blank", false));
    assert!(policy::allows(
        FRAME_NAME,
        false,
        "https://evil.example/#x",
        true
    ));
    assert!(!policy::allows(
        FRAME_NAME,
        false,
        "https://evil.example/",
        false
    ));
}

#[test]
fn a_script_that_renames_its_frame_cannot_leave_either() {
    assert!(!policy::allows("", true, "https://evil.example/", false));
}

#[test]
fn other_frames_navigate_as_before() {
    assert!(policy::allows(
        "browser",
        false,
        "https://example.com/",
        false
    ));
}

#[test]
fn the_heading_read_is_the_last_past_the_upper_third() {
    assert_eq!(
        policy::reading(&[-900.0, -300.0, 150.0, 420.0], 600.0),
        Some(2)
    );
    assert_eq!(
        policy::reading(&[-900.0, -300.0, 201.0, 420.0], 600.0),
        Some(1)
    );
    assert_eq!(
        policy::reading(&[-900.0, -300.0, 200.0, 420.0], 600.0),
        Some(2)
    );
}

#[test]
fn at_the_top_the_first_and_without_headings_none() {
    assert_eq!(policy::reading(&[320.0, 900.0], 600.0), Some(0));
    assert_eq!(
        policy::reading(&[f64::INFINITY, f64::INFINITY], 600.0),
        Some(0)
    );
    assert_eq!(policy::reading(&[], 600.0), None);
}

#[test]
fn scripts_run_only_when_the_policy_allows_and_nothing_reaches_the_network() {
    let blocked = policy::content_security_policy(Scripts::Blocked);
    let allowed = policy::content_security_policy(Scripts::Allowed);
    assert!(blocked.contains("script-src 'none'"));
    assert!(allowed.contains("script-src 'unsafe-inline'"));
    for csp in [blocked, allowed] {
        assert!(csp.starts_with("default-src 'none'"));
        assert!(csp.contains("connect-src 'none'"));
        assert!(!csp.contains("http"));
    }
}

#[test]
fn positions_are_held_within_the_farthest() {
    assert_eq!(policy::within(120.4), 120);
    assert_eq!(policy::within(2_000_000.0), FARTHEST);
    assert_eq!(policy::within(-2_000_000.0), -FARTHEST);
    assert_eq!(policy::within(f64::NAN), 0);
}

#[test]
fn reports_of_every_kind_are_read() {
    assert_eq!(
        report::parse(r#"{"kind":"heading","id":"intro"}"#),
        Some(Report::Heading { id: "intro".into() })
    );
    assert_eq!(
        report::parse(r#"{"kind":"mark","id":"t1"}"#),
        Some(Report::Mark { id: "t1".into() })
    );
    assert_eq!(
        report::parse(r#"{"kind":"scroll","x":0,"y":40}"#),
        Some(Report::Scroll { x: 0, y: 40 })
    );
    assert_eq!(report::parse(r#"{"kind":"press"}"#), Some(Report::Press {}));
    assert_eq!(
        report::parse(r#"{"kind":"escape"}"#),
        Some(Report::Escape {})
    );
    assert_eq!(
        report::parse(r#"{"kind":"marks","items":[{"id":"t1","top":120}]}"#),
        Some(Report::Marks {
            items: vec![Mark {
                id: "t1".into(),
                top: 120
            }]
        })
    );
    let pick = report::parse(
        r#"{"kind":"pick","block":3,"quote":"El total","rect":{"left":1,"top":2,"width":3,"height":4}}"#,
    );
    assert!(matches!(
        pick,
        Some(Report::Pick {
            block: 3,
            quote: Some(_),
            ..
        })
    ));
}

#[test]
fn anything_that_is_not_a_report_is_dropped() {
    let too_many: Vec<String> = (0..=MAX_MARKS)
        .map(|i| format!(r#"{{"id":"t{i}","top":0}}"#))
        .collect();
    let cases = [
        "not json".to_owned(),
        r#"{"kind":"heading","id":""}"#.to_owned(),
        r#"{"kind":"heading","id":"a","extra":1}"#.to_owned(),
        r#"{"kind":"press","id":"a"}"#.to_owned(),
        r#"{"kind":"scroll","x":1.5,"y":0}"#.to_owned(),
        r#"{"kind":"scroll","x":1000001,"y":0}"#.to_owned(),
        r#"{"kind":"pick","block":-1,"rect":{"left":0,"top":0,"width":0,"height":0}}"#.to_owned(),
        r#"{"kind":"pick","block":1,"rect":{"left":0,"top":0,"width":-1,"height":0}}"#.to_owned(),
        r#"{"kind":"pick","block":1,"quote":"","rect":{"left":0,"top":0,"width":0,"height":0}}"#
            .to_owned(),
        format!(r#"{{"kind":"mark","id":"{}"}}"#, "a".repeat(257)),
        format!(r#"{{"kind":"marks","items":[{}]}}"#, too_many.join(",")),
        format!(
            r#"{{"kind":"mark","id":"a","pad":"{}"}}"#,
            "x".repeat(40_000)
        ),
    ];
    for case in cases {
        assert_eq!(report::parse(&case), None, "{case}");
    }
}

fn loaded() -> WebPane {
    let mut pane = WebPane::new(4);
    let load = Request::Load {
        html: "<p>hola</p>".into(),
        scripts: Scripts::Blocked,
    };
    assert_eq!(
        pane.apply(&load),
        Ok(Some(Frame {
            pane: 4,
            document: 1
        }))
    );
    pane
}

#[test]
fn reports_are_kept_only_for_their_own_document() {
    let mut pane = loaded();
    assert_eq!(pane.frame_name(), format!("{FRAME_NAME}:4"));
    assert!(pane.ready(1).is_some());
    assert!(pane.receive(1, r#"{"kind":"press"}"#).is_some());
    let again = Request::Load {
        html: "<p>adiós</p>".into(),
        scripts: Scripts::Allowed,
    };
    assert!(pane.apply(&again).is_ok());
    assert_eq!(pane.receive(1, r#"{"kind":"press"}"#), None);
    assert_eq!(pane.ready(1), None);
    assert_eq!(
        pane.receive(2, r#"{"kind":"escape"}"#),
        Some(Seen::Report(
            Frame {
                pane: 4,
                document: 2
            },
            Report::Escape {}
        ))
    );
}

#[test]
fn a_disposed_pane_takes_nothing_and_reports_nothing() {
    let mut pane = loaded();
    assert_eq!(pane.apply(&Request::Dispose), Ok(None));
    assert_eq!(pane.receive(1, r#"{"kind":"press"}"#), None);
    assert_eq!(
        pane.apply(&Request::Post("x".into())),
        Err(Refused::Disposed)
    );
}

#[test]
fn bounds_never_go_negative_and_posts_wait_for_a_document() {
    let mut pane = WebPane::new(1);
    assert_eq!(
        pane.apply(&Request::Post("x".into())),
        Err(Refused::NotLoaded)
    );
    let empty = Request::Load {
        html: String::new(),
        scripts: Scripts::Blocked,
    };
    assert_eq!(pane.apply(&empty), Err(Refused::TooLarge));
    let bounds = Bounds {
        x: 10.0,
        y: 20.0,
        width: -5.0,
        height: 300.0,
    };
    assert!(pane.apply(&Request::SetBounds(bounds)).is_ok());
    assert_eq!(pane.bounds().map(|b| b.width), Some(0.0));
}
