//! The audit against its broken fixture and its budget reading.

use crate::budgets::{Budgets, FlowBudget};
use crate::timing::Timing;
use crate::{fixtures, flows, report};

#[test]
fn the_popped_overlay_fails_u1_and_u2() {
    for flow in fixtures::all() {
        let r = report::run(flow);
        assert!(!r.u1_pass, "{}: U1 passed", r.id);
        assert!(!r.u2_pass, "{}: U2 passed", r.id);
        assert!(r.motion.issues.iter().any(|i| i.class == "pop"));
    }
}

#[test]
fn the_hello_flow_passes() {
    let r = report::run(&flows::HELLO);
    assert!(r.u1_pass && r.u2_pass, "{:?}", r.motion.issues);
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
