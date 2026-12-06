use systemprompt_plans_runner::machine::{State, counted, from_disk, short, to_disk};
use systemprompt_plans_runner::reason::code;
use systemprompt_device_members::routines::plans::PhaseStatus;

fn running(attempt: u64, round: u32) -> State {
    State::Running {
        attempt,
        round,
        session: Some("s1".to_owned()),
    }
}

#[test]
fn the_disk_keeps_the_place_a_restart_needs() {
    let place = to_disk(&running(3, 2));
    assert_eq!(place.status, PhaseStatus::Running);
    let back = from_disk(Some(place.status), place.round, place.session, None);
    assert_eq!(back, running(0, 2));
    assert_eq!(
        from_disk(Some(PhaseStatus::Skipped), None, None, None),
        State::Cancelled
    );
}

#[test]
fn test_runner_summaries_are_counted() {
    assert_eq!(counted("Ran 12 tests in 0.3s\nOK"), Some(12));
    assert_eq!(
        counted("==== 3 passed, 1 failed, 2 skipped in 0.12s ===="),
        Some(4)
    );
    assert_eq!(
        counted("Tests:       1 skipped, 4 passed, 5 total"),
        Some(4)
    );
    assert_eq!(counted("  7 passing (20ms)\n  1 failing"), Some(8));
    assert_eq!(counted("nothing here"), None);
    assert_eq!(counted("collected 0 items"), Some(0));
}

#[test]
fn a_passing_check_with_too_few_tests_is_short() {
    assert_eq!(
        short("collected 0 items", None).map(|r| r.code),
        Some(code::NO_TESTS.to_owned())
    );
    assert_eq!(
        short("Ran 2 tests in 0.1s", Some(3)).map(|r| r.code),
        Some(code::FEWER.to_owned())
    );
    assert_eq!(
        short("no summary", Some(1)).map(|r| r.code),
        Some(code::COUNT_UNKNOWN.to_owned())
    );
    assert_eq!(short("Ran 3 tests in 0.1s", Some(3)), None);
}
