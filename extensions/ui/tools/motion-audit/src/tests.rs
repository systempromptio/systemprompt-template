//! The audit against its broken fixtures, the allowed-motion table on
//! hand-built tracks, and its budget reading.

use crate::allowed::{self, Window};
use crate::budgets::{Budgets, FlowBudget};
use crate::sample::Pose;
use crate::timing::Timing;
use crate::{fixtures, flows, report};

#[test]
fn every_fixture_fails_the_allowed_motion() {
    for flow in fixtures::all() {
        let r = report::run(flow);
        assert!(!r.motion_pass, "{}: N1 passed", r.id);
    }
    let kinds = |flow| -> Vec<String> {
        report::run(flow)
            .motion
            .issues
            .into_iter()
            .map(|i| i.kind)
            .collect()
    };
    assert!(
        kinds(&fixtures::STAGGERED_LIST)
            .iter()
            .any(|k| k == "fade" || k == "stagger")
    );
    assert!(kinds(&fixtures::FLOWN_CARD).iter().any(|k| k == "flight"));
}

#[test]
fn the_hello_flow_passes() {
    let r = report::run(&flows::HELLO);
    assert!(r.motion_pass && r.u2_pass, "{:?}", r.motion.issues);
}

// Why: a track from the frame before an act, one pose a frame at 60 Hz.
fn track(frames: usize, at: impl Fn(f32) -> Pose) -> Vec<Option<Pose>> {
    (0..=frames)
        .map(|j| Some(at(j as f32 / frames as f32)))
        .chain(std::iter::repeat_n(Some(at(1.0)), 4))
        .collect()
}

fn judge(t: &[Option<Pose>], overlay: bool, reduced: bool) -> Option<&'static str> {
    let w = Window {
        track: t,
        overlay,
        reduced,
    };
    allowed::judge(&w, false).map(|b| b.0)
}

#[test]
fn an_overlay_fades_quickly_and_nothing_else_fades() {
    let fade = |n| track(n, |f| [0.0, 2.0 * (1.0 - f), 100.0, 50.0, f, 1.0]);
    assert_eq!(judge(&fade(6), true, false), None, "100 ms in");
    assert_eq!(judge(&fade(14), true, false), Some("slow-fade"));
    assert_eq!(
        judge(&fade(6), false, false),
        Some("fade"),
        "not an overlay"
    );
    let far = track(6, |f| [0.0, 24.0 * (1.0 - f), 100.0, 50.0, f, 1.0]);
    assert_eq!(judge(&far, true, false), Some("travel"));
    let zoom = track(6, |f| [0.0, 0.0, 100.0, 50.0, f, 0.96 + 0.04 * f]);
    assert_eq!(judge(&zoom, true, false), Some("scale"));
}

#[test]
fn a_panel_changes_width_without_bounce_and_nothing_flies() {
    let width = |n| track(n, |f| [0.0, 0.0, 200.0 + 80.0 * f, 600.0, 1.0, 1.0]);
    assert_eq!(judge(&width(9), false, false), None, "150 ms");
    assert_eq!(judge(&width(30), false, false), Some("slow"));
    assert_eq!(
        judge(&width(9), false, true),
        Some("slow"),
        "instant when reduced"
    );
    let bounce = track(9, |f| {
        let over = if f > 0.7 {
            1.1 - (f - 0.7) / 3.0
        } else {
            f / 0.7 * 1.1
        };
        [0.0, 0.0, 200.0 + 80.0 * over, 600.0, 1.0, 1.0]
    });
    assert_eq!(judge(&bounce, false, false), Some("bounce"));
    let flight = track(9, |f| {
        [
            300.0 * f,
            400.0 * f,
            300.0 * f + 80.0,
            400.0 * f + 20.0,
            1.0,
            1.0,
        ]
    });
    assert_eq!(judge(&flight, false, false), Some("flight"));
    let disclosure = track(7, |f| [0.0, 0.0, 300.0, 28.0 + 120.0 * f, 1.0, 1.0]);
    assert_eq!(judge(&disclosure, false, false), None, "120 ms");
}

fn timing(p95: f64, mounts: usize) -> Timing {
    Timing {
        cold_start_ms: 10.0,
        commits: 3,
        commit_p95_ms: p95,
        commit_max_ms: p95,
        mounts_max: mounts,
    }
}

#[test]
fn a_measurement_over_its_budget_is_named() {
    let text = r#"{"provisional":false,"cold_start_ms":400,"flows":{"hello":{"commit_p95_ms":4,"commit_max_ms":8,"mounts_max":8}}}"#;
    let b: Budgets = serde_json::from_str(text).expect("budgets");
    assert_eq!(
        b.flows["hello"],
        FlowBudget {
            commit_p95_ms: 4.0,
            commit_max_ms: 8.0,
            mounts_max: 8
        }
    );
    assert!(b.over(&[("hello", &timing(3.0, 8))]).is_empty());
    assert_eq!(b.over(&[("hello", &timing(5.0, 8))]).len(), 1);
    assert_eq!(b.over(&[("hello", &timing(3.0, 9))]).len(), 1);
    assert_eq!(b.over(&[("chat", &timing(1.0, 1))]).len(), 1, "no budget");
}

#[test]
fn the_tracked_budgets_file_reads() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../budgets.json");
    let b = Budgets::load(&path).expect("budgets.json");
    for flow in flows::all() {
        assert!(
            b.flows.contains_key(flow.id()),
            "{} has no budget",
            flow.id()
        );
    }
}
