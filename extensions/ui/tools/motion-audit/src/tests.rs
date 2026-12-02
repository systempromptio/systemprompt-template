//! The audit against its broken fixtures (one per rule), the Fluent
//! allowed-motion table on hand-built tracks, and its budget reading.

use crate::allowed::{self, Window};
use crate::budgets::{Budgets, FlowBudget};
use crate::sample::Pose;
use crate::timing::Timing;
use crate::{fixtures, fixtures_fluent, flows, report};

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
    let has = |flow, kind: &str| kinds(flow).iter().any(|k| k == kind);
    assert!(has(&fixtures_fluent::OFF_TOKEN_MENU, "off-token"));
    assert!(has(&fixtures_fluent::SCALED_MENU, "scale"));
    assert!(has(&fixtures_fluent::SIGNATURE_OFF, "signature"));
    assert!(has(&fixtures_fluent::SIGNATURE_OFF, "reduced-signature"));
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

fn judge(t: &[Option<Pose>], overlay: bool, dialog: bool, reduced: bool) -> Option<&'static str> {
    let w = Window {
        track: t,
        overlay,
        dialog,
        reduced,
    };
    allowed::judge(&w, false).map(|b| b.0)
}

// Why: frames at 60 Hz for each token: `fast` 5, `normal` 10, `slow` 15.
const FAST: usize = 5;
const NORMAL: usize = 10;
const SLOW: usize = 15;

#[test]
fn a_flyout_rises_8_points_in_on_normal_and_fades_out_on_fast() {
    let rise = |n, by: f32| track(n, move |f| [0.0, by * (1.0 - f), 100.0, 50.0, f, 1.0]);
    assert_eq!(
        judge(&rise(NORMAL, 8.0), true, false, false),
        None,
        "normal in"
    );
    assert_eq!(
        judge(&rise(7, 8.0), true, false, false),
        Some("off-token"),
        "117 ms"
    );
    assert_eq!(
        judge(&rise(30, 8.0), true, false, false),
        Some("off-token"),
        "500 ms"
    );
    assert_eq!(
        judge(&rise(NORMAL, 24.0), true, false, false),
        Some("travel")
    );
    let out = |n| track(n, |f| [0.0, 0.0, 100.0, 50.0, 1.0 - f, 1.0]);
    assert_eq!(judge(&out(FAST), true, false, false), None, "fast out");
    assert_eq!(judge(&out(NORMAL), true, false, false), Some("off-token"));
}

#[test]
fn only_a_dialog_grows_from_098_on_slow() {
    let grow = |n, from: f32| {
        track(n, move |f| {
            [0.0, 0.0, 100.0, 50.0, f, (1.0 - from).mul_add(f, from)]
        })
    };
    assert_eq!(judge(&grow(SLOW, 0.98), true, true, false), None, "slow in");
    assert_eq!(
        judge(&grow(NORMAL, 0.98), true, true, false),
        Some("off-token")
    );
    assert_eq!(judge(&grow(SLOW, 0.9), true, true, false), Some("scale"));
    assert_eq!(
        judge(&grow(NORMAL, 0.98), true, false, false),
        Some("scale"),
        "a menu"
    );
}

#[test]
fn a_new_message_rises_4_points_once_and_nothing_else_fades_out() {
    let enter = |by: f32| track(NORMAL, move |f| [0.0, by * (1.0 - f), 300.0, 40.0, f, 1.0]);
    assert_eq!(judge(&enter(4.0), false, false, false), None);
    assert_eq!(judge(&enter(12.0), false, false, false), Some("travel"));
    let out = track(FAST, |f| [0.0, 0.0, 300.0, 40.0, 1.0 - f, 1.0]);
    assert_eq!(judge(&out, false, false, false), Some("fade"));
}

#[test]
fn layout_moves_on_the_spring_without_overshoot_and_nothing_flies() {
    let width = |n| {
        track(n, |f| {
            [0.0, 0.0, 80.0f32.mul_add(f, 200.0), 600.0, 1.0, 1.0]
        })
    };
    assert_eq!(
        judge(&width(SLOW), false, false, false),
        None,
        "a tab's width"
    );
    assert_eq!(judge(&width(60), false, false, false), Some("slow"));
    let bounce = track(SLOW, |f| {
        let over = if f > 0.7 {
            1.1 - (f - 0.7) / 3.0
        } else {
            f / 0.7 * 1.1
        };
        [0.0, 0.0, 80.0f32.mul_add(over, 200.0), 600.0, 1.0, 1.0]
    });
    assert_eq!(judge(&bounce, false, false, false), Some("bounce"));
    let flight = track(SLOW, |f| {
        [
            300.0 * f,
            400.0 * f,
            300.0f32.mul_add(f, 80.0),
            400.0f32.mul_add(f, 20.0),
            1.0,
            1.0,
        ]
    });
    assert_eq!(judge(&flight, false, false, false), Some("flight"));
    let disclosure = track(SLOW, |f| {
        [0.0, 0.0, 300.0, 120.0f32.mul_add(f, 28.0), 1.0, 1.0]
    });
    assert_eq!(judge(&disclosure, false, false, false), None);
}

#[test]
fn under_reduced_motion_everything_lands_at_once() {
    let width = track(SLOW, |f| {
        [0.0, 0.0, 80.0f32.mul_add(f, 200.0), 600.0, 1.0, 1.0]
    });
    assert_eq!(judge(&width, false, false, true), Some("reduced"));
    let fade = track(NORMAL, |f| [0.0, 0.0, 100.0, 50.0, f, 1.0]);
    assert_eq!(judge(&fade, true, false, true), Some("reduced"));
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
    assert_eq!(b.over(&[("hello", &timing(3.0, 8))]).len(), 0);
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
