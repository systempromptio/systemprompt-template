//! The settle walk over hand-built frames: a one-shot that ends past the
//! settle budget is played out and passes N1; a repeating loop outside the
//! ambient moment still fails it.

use std::collections::{BTreeMap, BTreeSet};

use super::super::{Seen, Watch, looping, record};
use super::under_way;
use crate::capture::Capture;
use crate::witness::Witness;

const BUDGET: usize = 90;
const BOUND: usize = 240;

fn at(path: &str, phase: f64) -> Seen {
    Seen {
        path: format!("splash/{path}"),
        key: None,
        parent: "splash".to_owned(),
        opacity: 1.0,
        looping: true,
        phase: Some(phase),
        exiting: false,
        bound: false,
    }
}

fn settle(phase: impl Fn(usize) -> f64) -> Watch {
    let mut w = Watch::default();
    for frame in 0..BUDGET + BOUND {
        if frame >= BUDGET && !under_way(&w) {
            break;
        }
        record(&mut w, &[at("build", phase(frame))]);
    }
    w
}

fn n1(w: &Watch) -> Result<(), crate::error::RuleViolation> {
    crate::native::check(&Capture {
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
        drawn: Vec::new(),
        witness: Witness {
            looping: looping(w),
            ..Witness::default()
        },
    })
}

#[test]
fn a_one_shot_ending_after_the_budget_is_played_out_and_passes_n1() {
    let end = 94.0;
    let w = settle(|f| (f as f64 / end).min(1.0));
    assert!(w.frame > BUDGET, "the walk ran past the budget");
    assert!(!under_way(&w));
    assert_eq!(looping(&w), Vec::<String>::new());
    assert!(n1(&w).is_ok());
}

#[test]
fn a_repeating_loop_outside_the_ambient_moment_still_fails_n1() {
    let w = settle(|f| (f as f64 / 30.0).rem_euclid(1.0));
    assert_eq!(w.frame, BUDGET, "a loop that wraps gets no extra frames");
    assert_eq!(looping(&w), vec!["splash/build".to_owned()]);
    assert!(n1(&w).is_err_and(|e| e.to_string().starts_with("N1")));
}

#[test]
fn a_one_shot_past_its_bound_is_still_motion_running() {
    let w = settle(|f| f as f64 / 1000.0);
    assert_eq!(w.frame, BUDGET + BOUND);
    assert!(n1(&w).is_err_and(|e| e.to_string().starts_with("N1")));
}
