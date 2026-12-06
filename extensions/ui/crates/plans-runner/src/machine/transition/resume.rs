//! Taking a phase up again: a retry, a recovery after a restart, and the
//! session a decision held once it settled.

use super::super::{AGAIN, ANSWERED, Effect, Ending, Event, Milestone, Next, State, WaitReason};
use super::step::{asking, bare, failure, notify, open, same, verify, wait_decision};

// Why: a phase a decision holds whose session may still work is taken up by
// following that session, so its work is not lost and nothing is written to a
// session that is still working.
pub(super) fn parked(
    state: &State,
    attempt: u64,
    question: Option<&str>,
    pending: bool,
    recovered: bool,
) -> Option<Next> {
    let State::Waiting {
        reason,
        detail,
        session: Some(_),
        ..
    } = state
    else {
        return None;
    };
    match reason {
        WaitReason::Decision => Some(Next {
            state: state.clone(),
            effects: vec![Effect::Follow {
                attempt,
                question: detail.clone(),
                stale: true,
            }],
        }),
        WaitReason::Permission => {
            let question = question?;
            Some(Next {
                state: taken_up(state, attempt, pending).state,
                effects: vec![Effect::Follow {
                    attempt,
                    question: question.to_owned(),
                    stale: recovered,
                }],
            })
        },
        WaitReason::Check => None,
    }
}

pub(super) fn settled(state: &State, event: &Event) -> Next {
    let Event::Followed {
        attempt,
        outcome,
        detail,
        held,
        paused,
        question,
        stale,
    } = event
    else {
        return same(state);
    };
    let decision = matches!(
        state,
        State::Waiting {
            reason: WaitReason::Decision,
            ..
        }
    );
    let own = matches!(state, State::Running { .. } | State::Waiting { .. })
        && state.attempt() == Some(*attempt);
    let Some(session) = state.session().map(str::to_owned) else {
        return same(state);
    };
    if !(decision || own) {
        return same(state);
    }
    let round = state.round();
    if held.is_some() || *paused {
        if decision {
            return same(state);
        }
        let question = held.as_deref().unwrap_or(question);
        return bare(wait_decision(question, round, Some(session)));
    }
    if *outcome == Ending::Failed && !*stale {
        return notify(
            State::Blocked {
                reason: failure(detail.as_deref()),
                round,
                session: Some(session),
            },
            Milestone::Blocked,
        );
    }
    Next {
        state: State::Running {
            attempt: *attempt,
            round,
            session: Some(session),
        },
        effects: vec![Effect::Prompt {
            attempt: *attempt,
            text: ANSWERED.to_owned(),
        }],
    }
}

pub(super) fn retried(state: &State, attempt: u64, held: Option<&str>) -> Next {
    if held.is_some() {
        return same(state);
    }
    match state {
        State::Waiting {
            reason: WaitReason::Check,
            round,
            session,
            ..
        } => verify(attempt, *round, session.clone()),
        State::Blocked {
            round,
            session: None,
            ..
        } => open(attempt, round + 1),
        State::Blocked {
            reason,
            round,
            session: Some(session),
        } => Next {
            state: State::Running {
                attempt,
                round: round + 1,
                session: Some(session.clone()),
            },
            effects: vec![Effect::Prompt {
                attempt,
                text: format!("{AGAIN}\n\nWhy it was blocked: {}", reason.for_model()),
            }],
        },
        _ => same(state),
    }
}

pub(super) fn recovered(state: &State, attempt: u64, pending: bool, held: Option<&str>) -> Next {
    if let Some(next) = parked(state, attempt, held, pending, true) {
        return next;
    }
    match state {
        State::Waiting {
            reason: WaitReason::Permission,
            ..
        } => taken_up(state, attempt, pending),
        State::Verifying { round, session, .. } => verify(attempt, *round, Some(session.clone())),
        State::Running {
            round,
            session: None,
            ..
        } => open(attempt, *round),
        State::Running {
            round,
            session: Some(session),
            ..
        } => {
            let state = if pending {
                asking(attempt, *round, session.clone())
            } else {
                State::Running {
                    attempt,
                    round: *round,
                    session: Some(session.clone()),
                }
            };
            let effect = held.map_or(Effect::Wait { attempt }, |question| Effect::Follow {
                attempt,
                question: question.to_owned(),
                stale: true,
            });
            Next {
                state,
                effects: vec![effect],
            }
        },
        _ => same(state),
    }
}

pub(super) fn taken_up(state: &State, attempt: u64, pending: bool) -> Next {
    let State::Waiting {
        round,
        session: Some(session),
        ..
    } = state
    else {
        return same(state);
    };
    let state = if pending {
        asking(attempt, *round, session.clone())
    } else {
        State::Running {
            attempt,
            round: *round,
            session: Some(session.clone()),
        }
    };
    Next {
        state,
        effects: vec![Effect::Wait { attempt }],
    }
}
