//! Each rule kind checked against a hand-built capture.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::layout::Geometry;

fn capture(focused: Option<&str>, history: &[Option<&str>]) -> Capture {
    let at = |chain: &[&str], rect: [f32; 4]| Geometry {
        chain: chain.iter().map(|s| (*s).to_owned()).collect(),
        rect,
        visible: rect,
        ..Geometry::default()
    };
    Capture {
        // JSON: a capture holds the toolkit's tree dump; these rules never read it.
        tree: serde_json::Value::Null,
        busy: BTreeSet::new(),
        elements: BTreeMap::new(),
        geometry: vec![
            at(&["dialog"], [10.0, 10.0, 200.0, 100.0]),
            at(&["dialog", "ok"], [20.0, 80.0, 40.0, 20.0]),
        ],
        viewport: (390.0, 844.0),
        focus: vec!["ok".to_owned(), "cancel".to_owned()],
        stops: vec![
            vec!["dialog".to_owned(), "ok".to_owned()],
            vec!["dialog".to_owned(), "cancel".to_owned()],
        ],
        cycled: true,
        focused: focused.map(str::to_owned),
        drawn: Vec::new(),
        witness: crate::witness::Witness::default(),
        history: history.iter().map(|h| h.map(str::to_owned)).collect(),
    }
}

fn rule(json: &str) -> Rule {
    serde_json::from_str(json).expect("a rule")
}

#[test]
fn the_gallery_rule_shape_reads_and_writes_unchanged() {
    let text = r#"{"rule":"inset","node":"ok","container":"dialog","min":8}"#;
    let read = rule(text);
    assert_eq!(serde_json::to_string(&read).expect("writes"), text);
    assert!(serde_json::from_str::<Rule>(r#"{"rule":"below","node":"a"}"#).is_err());
    assert!(
        serde_json::from_str::<Rule>(r#"{"rule":"below","node":"a","anchor":"b","x":1}"#).is_err()
    );
}

#[test]
fn the_viewport_is_the_cells() {
    let got = capture(None, &[]);
    assert!(
        rule(r#"{"rule":"in_viewport","node":"dialog"}"#)
            .check(&got)
            .is_ok()
    );
    let mut wide = got;
    wide.viewport = (100.0, 100.0);
    assert!(
        rule(r#"{"rule":"in_viewport","node":"dialog"}"#)
            .check(&wide)
            .is_err()
    );
}

#[test]
fn focused_names_where_focus_is() {
    let r = rule(r#"{"rule":"focused","node":"ok"}"#);
    assert!(r.check(&capture(Some("ok"), &[])).is_ok());
    assert!(r.check(&capture(Some("cancel"), &[])).is_err());
    assert!(r.check(&capture(None, &[])).is_err());
}

#[test]
fn a_trap_holds_every_stop_and_cycles() {
    let r = rule(r#"{"rule":"focus_trapped","within":"dialog"}"#);
    let got = capture(None, &[]);
    assert!(r.check(&got).is_ok());
    let mut open = capture(None, &[]);
    open.cycled = false;
    assert!(r.check(&open).is_err());
    let mut leaks = capture(None, &[]);
    leaks.stops[1] = vec!["page".to_owned(), "cancel".to_owned()];
    assert!(r.check(&leaks).is_err());
}

#[test]
fn restored_focus_left_the_opener_first() {
    let r = rule(r#"{"rule":"focus_restored","opener":"open"}"#);
    assert!(
        r.check(&capture(
            Some("open"),
            &[Some("open"), Some("ok"), Some("open")]
        ))
        .is_ok()
    );
    assert!(
        r.check(&capture(Some("open"), &[Some("open"), Some("open")]))
            .is_err()
    );
    assert!(r.check(&capture(Some("ok"), &[Some("ok")])).is_err());
}
