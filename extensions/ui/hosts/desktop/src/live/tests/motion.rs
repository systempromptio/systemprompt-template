//! The walk's reduced-motion override: only an explicit 1 (or true) forces
//! it; anything else leaves the system's preference.

use super::super::motion::forced;

#[test]
fn only_an_explicit_one_forces_reduced_motion() {
    assert!(forced(Some("1")));
    assert!(forced(Some(" true ")));
    assert!(!forced(Some("0")));
    assert!(!forced(Some("")));
    assert!(!forced(None));
}
