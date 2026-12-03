//! Tests for the keep-awake lease (`DynWork`'s test/routines/main.test.ts:
//! a run that starts keeps the computer awake).

use super::*;

#[test]
fn the_first_run_to_start_holds_and_later_ones_ask_nothing() {
    let mut awake = KeepAwake::default();
    assert_eq!(awake.started("run_a"), Some(AwakeAsk::Hold));
    assert_eq!(awake.started("run_b"), None);
    assert_eq!(awake.started("run_a"), None);
    assert!(awake.held());
}

#[test]
fn the_last_run_to_end_releases() {
    let mut awake = KeepAwake::default();
    awake.started("run_a");
    awake.started("run_b");
    assert_eq!(awake.ended("run_a"), None);
    assert_eq!(awake.ended("run_b"), Some(AwakeAsk::Release));
    assert!(!awake.held());
}

#[test]
fn a_run_not_in_flight_ending_asks_nothing() {
    let mut awake = KeepAwake::default();
    assert_eq!(awake.ended("run_a"), None);
    awake.started("run_a");
    awake.ended("run_a");
    assert_eq!(awake.ended("run_a"), None);
}

#[test]
fn clearing_releases_only_a_held_lease() {
    let mut awake = KeepAwake::default();
    assert_eq!(awake.clear(), None);
    awake.started("run_a");
    assert_eq!(awake.clear(), Some(AwakeAsk::Release));
    assert!(!awake.held());
}

#[test]
fn releasing_a_hold_never_taken_is_quiet() {
    let mut hold = Hold::default();
    assert!(hold.apply(AwakeAsk::Release).is_ok());
}

#[cfg(unix)]
#[test]
fn a_hold_whose_process_exited_is_taken_again() -> io::Result<()> {
    let mut gone = Command::new("true").spawn()?;
    let pid = gone.id();
    gone.wait()?;
    let mut hold = Hold { child: Some(gone) };
    // Why: discard-ok: the hold tool may be missing; the dead child must go.
    drop(hold.apply(AwakeAsk::Hold));
    assert_ne!(hold.child.as_ref().map(Child::id), Some(pid));
    Ok(())
}
