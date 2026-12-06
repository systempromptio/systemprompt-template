use systemprompt_plans_runner::machine::{
    COMPLETE, Effect, Ending, Event, Milestone, Outcome, State, WaitReason, transition,
};
use systemprompt_plans_runner::reason::{Reason, code};

fn running(attempt: u64, round: u32) -> State {
    State::Running {
        attempt,
        round,
        session: Some("s1".to_owned()),
    }
}

#[test]
fn a_pending_phase_opens_its_session_on_round_one() {
    let next = transition(
        &State::Pending,
        &Event::Start {
            attempt: 1,
            person: false,
            held: None,
            pending: false,
        },
    );
    assert_eq!(
        next.state,
        State::Running {
            attempt: 1,
            round: 1,
            session: None
        }
    );
    assert_eq!(next.effects, vec![Effect::Open { attempt: 1 }]);
}

#[test]
fn a_person_phase_waits_for_the_person_and_finishes_done() {
    let next = transition(
        &State::Pending,
        &Event::Start {
            attempt: 1,
            person: true,
            held: None,
            pending: false,
        },
    );
    assert_eq!(next.state, State::Person);
    let done = transition(&next.state, &Event::Finish);
    assert_eq!(done.state, State::Done { round: 0 });
    assert_eq!(done.effects, vec![Effect::Notify(Milestone::Done)]);
}

#[test]
fn a_held_phase_waits_for_its_decision() {
    let next = transition(
        &State::Pending,
        &Event::Start {
            attempt: 1,
            person: false,
            held: Some("which?".to_owned()),
            pending: false,
        },
    );
    assert!(matches!(
        next.state,
        State::Waiting {
            reason: WaitReason::Decision,
            ..
        }
    ));
    assert_eq!(next.effects.len(), 0);
}

#[test]
fn a_session_ending_with_the_completion_line_goes_to_its_check() {
    let next = transition(
        &running(2, 1),
        &Event::Idle {
            attempt: 2,
            outcome: Ending::Finished,
            detail: None,
            held: None,
            answered: false,
        },
    );
    assert_eq!(
        next.state,
        State::Verifying {
            attempt: 2,
            round: 1,
            session: "s1".to_owned()
        }
    );
    assert_eq!(
        next.effects,
        vec![Effect::Verify {
            attempt: 2,
            round: 1
        }]
    );
    assert!(COMPLETE.contains("PHASE"));
}

#[test]
fn a_cut_session_is_interrupted_and_resumes_in_place() {
    let cut = transition(
        &running(2, 1),
        &Event::Idle {
            attempt: 2,
            outcome: Ending::Cut,
            detail: None,
            held: None,
            answered: false,
        },
    );
    assert_eq!(
        cut.state,
        State::Interrupted {
            round: 1,
            session: "s1".to_owned()
        }
    );
    let resumed = transition(
        &cut.state,
        &Event::Start {
            attempt: 3,
            person: false,
            held: None,
            pending: false,
        },
    );
    assert!(matches!(
        resumed.effects.as_slice(),
        [Effect::Prompt { attempt: 3, .. }]
    ));
}

#[test]
fn a_result_of_another_attempt_is_ignored() {
    let next = transition(
        &running(2, 1),
        &Event::Idle {
            attempt: 1,
            outcome: Ending::Failed,
            detail: None,
            held: None,
            answered: false,
        },
    );
    assert_eq!(next.state, running(2, 1));
}

#[test]
fn a_failed_check_spends_a_round_then_blocks_at_the_last() {
    let verifying = State::Verifying {
        attempt: 2,
        round: 1,
        session: "s1".to_owned(),
    };
    let fail = Outcome::Fail {
        reason: Reason::code(code::CHECK_FAILED),
        tail: "boom".to_owned(),
    };
    let again = transition(
        &verifying,
        &Event::Checked {
            attempt: 2,
            rounds: 2,
            outcome: fail.clone(),
        },
    );
    assert_eq!(again.state.round(), 2);
    assert!(matches!(again.effects.as_slice(), [Effect::Prompt { .. }]));
    let last = State::Verifying {
        attempt: 2,
        round: 2,
        session: "s1".to_owned(),
    };
    let blocked = transition(
        &last,
        &Event::Checked {
            attempt: 2,
            rounds: 2,
            outcome: fail,
        },
    );
    assert!(matches!(blocked.state, State::Blocked { .. }));
    assert_eq!(blocked.effects, vec![Effect::Notify(Milestone::Blocked)]);
}

#[test]
fn a_check_that_could_not_run_waits_and_a_retry_runs_it_again() {
    let verifying = State::Verifying {
        attempt: 2,
        round: 1,
        session: "s1".to_owned(),
    };
    let outcome = Outcome::Unapproved {
        reason: Reason::code(code::UNAPPROVED),
    };
    let waiting = transition(
        &verifying,
        &Event::Checked {
            attempt: 2,
            rounds: 3,
            outcome,
        },
    );
    assert!(matches!(
        waiting.state,
        State::Waiting {
            reason: WaitReason::Check,
            ..
        }
    ));
    let retried = transition(
        &waiting.state,
        &Event::Retry {
            attempt: 3,
            held: None,
        },
    );
    assert_eq!(
        retried.effects,
        vec![Effect::Verify {
            attempt: 3,
            round: 1
        }]
    );
}

#[test]
fn a_retry_never_answers_a_pending_decision() {
    let blocked = State::Blocked {
        reason: Reason::code(code::NO_REASON),
        round: 1,
        session: None,
    };
    let next = transition(
        &blocked,
        &Event::Retry {
            attempt: 4,
            held: Some("q".to_owned()),
        },
    );
    assert_eq!(next.state, blocked);
}

#[test]
fn a_permission_wait_keeps_its_attempt_and_works_again_on_the_reply() {
    let asked = transition(&running(2, 1), &Event::PermissionAsked { attempt: 2 });
    assert!(matches!(
        asked.state,
        State::Waiting {
            reason: WaitReason::Permission,
            attempt: Some(2),
            ..
        }
    ));
    let replied = transition(&asked.state, &Event::PermissionReplied { attempt: 2 });
    assert_eq!(replied.state, running(2, 1));
}

#[test]
fn a_recovered_working_phase_with_a_session_waits_for_it() {
    let next = transition(
        &running(0, 1),
        &Event::Recover {
            attempt: 5,
            pending: false,
            held: None,
        },
    );
    assert_eq!(next.effects, vec![Effect::Wait { attempt: 5 }]);
}

#[test]
fn cancel_ends_any_phase_not_done() {
    assert_eq!(
        transition(&running(1, 1), &Event::Cancel).state,
        State::Cancelled
    );
    assert_eq!(
        transition(&State::Done { round: 1 }, &Event::Cancel).state,
        State::Done { round: 1 }
    );
}
