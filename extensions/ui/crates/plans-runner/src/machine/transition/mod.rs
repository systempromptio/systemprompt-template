//! The pure transition of a phase's state.

mod resume;
mod step;

use resume::{parked, recovered, retried, settled, taken_up};
use step::{asking, bare, blocked, failure, notify, open, same, verify, wait_decision, working};

use super::{
    ANSWERED, COMPLETE, Effect, Ending, Event, Milestone, Next, Outcome, RESUME, State, WaitReason,
};
use crate::reason::{Reason, code};

pub fn transition(state: &State, event: &Event) -> Next {
    if let Some(next) = lifecycle(state, event) {
        return next;
    }
    let Some(attempt) = event.result_attempt() else {
        return same(state);
    };
    if state.attempt() != Some(attempt) {
        return same(state);
    }
    match event {
        Event::PermissionAsked { .. } => match state {
            State::Running {
                attempt,
                round,
                session: Some(session),
            } => bare(asking(*attempt, *round, session.clone())),
            _ => same(state),
        },
        Event::PermissionReplied { .. } => working(state).map_or_else(|| same(state), bare),
        Event::Failed { reason, .. } => match state {
            State::Running { .. }
            | State::Verifying { .. }
            | State::Waiting {
                reason: WaitReason::Permission,
                ..
            } => blocked(reason.clone(), state),
            _ => same(state),
        },
        Event::Opened { session, .. } => match state {
            State::Running {
                attempt,
                round,
                session: None,
            } => bare(State::Running {
                attempt: *attempt,
                round: *round,
                session: Some(session.clone()),
            }),
            _ => same(state),
        },
        Event::Idle {
            outcome,
            detail,
            held,
            answered,
            ..
        } => {
            let running = working(state).unwrap_or_else(|| state.clone());
            match running {
                State::Running {
                    attempt,
                    round,
                    session: Some(session),
                } => idled(
                    (attempt, round, session),
                    *outcome,
                    detail.as_deref(),
                    held.as_deref(),
                    *answered,
                ),
                _ => same(state),
            }
        },
        Event::Checked {
            rounds, outcome, ..
        } => match state {
            State::Verifying {
                attempt,
                round,
                session,
            } => checked((*attempt, *round, session.clone()), *rounds, outcome),
            _ => same(state),
        },
        _ => same(state),
    }
}

fn lifecycle(state: &State, event: &Event) -> Option<Next> {
    let next = match event {
        Event::Cancel => {
            if matches!(state, State::Done { .. } | State::Cancelled) {
                same(state)
            } else {
                bare(State::Cancelled)
            }
        },
        Event::Finish => {
            if *state == State::Person {
                notify(State::Done { round: 0 }, Milestone::Done)
            } else {
                same(state)
            }
        },
        Event::Start {
            attempt,
            person,
            held,
            pending,
        } => started(state, *attempt, *person, held.as_deref(), *pending),
        Event::Retry { attempt, held } => retried(state, *attempt, held.as_deref()),
        Event::Recover {
            attempt,
            pending,
            held,
        } => recovered(state, *attempt, *pending, held.as_deref()),
        Event::Followed { .. } => settled(state, event),
        _ => return None,
    };
    Some(next)
}

fn started(state: &State, attempt: u64, person: bool, held: Option<&str>, pending: bool) -> Next {
    match state {
        State::Pending => {
            if let Some(question) = held {
                return bare(wait_decision(question, 0, None));
            }
            if person {
                return bare(State::Person);
            }
            return open(attempt, 1);
        },
        State::Interrupted { round, session } => {
            if let Some(question) = held {
                return bare(wait_decision(question, *round, Some(session.clone())));
            }
            return Next {
                state: State::Running {
                    attempt,
                    round: *round,
                    session: Some(session.clone()),
                },
                effects: vec![Effect::Prompt {
                    attempt,
                    text: RESUME.to_owned(),
                }],
            };
        },
        _ => {},
    }
    if let Some(next) = parked(state, attempt, held, pending, false) {
        return next;
    }
    match state {
        State::Waiting {
            reason: WaitReason::Permission,
            ..
        } => taken_up(state, attempt, pending),
        State::Waiting {
            reason: WaitReason::Decision,
            round,
            ..
        } => {
            if held.is_some() {
                same(state)
            } else {
                open(attempt, (*round).max(1))
            }
        },
        State::Waiting {
            reason: WaitReason::Check,
            round,
            session,
            ..
        } => verify(attempt, *round, session.clone()),
        _ => same(state),
    }
}

fn idled(
    (attempt, round, session): (u64, u32, String),
    outcome: Ending,
    detail: Option<&str>,
    held: Option<&str>,
    answered: bool,
) -> Next {
    if let Some(question) = held {
        return bare(wait_decision(question, round, Some(session)));
    }
    if answered && outcome != Ending::Failed {
        return Next {
            state: State::Running {
                attempt,
                round,
                session: Some(session),
            },
            effects: vec![Effect::Prompt {
                attempt,
                text: ANSWERED.to_owned(),
            }],
        };
    }
    match outcome {
        Ending::Cut => bare(State::Interrupted { round, session }),
        Ending::Failed => notify(
            State::Blocked {
                reason: failure(detail),
                round,
                session: Some(session),
            },
            Milestone::Blocked,
        ),
        Ending::Finished => verify(attempt, round, Some(session)),
    }
}

fn checked((attempt, round, session): (u64, u32, String), rounds: u32, outcome: &Outcome) -> Next {
    match outcome {
        Outcome::Pass => notify(State::Done { round }, Milestone::Done),
        Outcome::Person => bare(State::Person),
        Outcome::Unrunnable { reason } | Outcome::Unapproved { reason } => bare(State::Waiting {
            reason: WaitReason::Check,
            detail: reason.code.clone(),
            message: Some(reason.clone()),
            attempt: None,
            round,
            session: Some(session),
        }),
        Outcome::Fail { reason, tail } => {
            if round >= rounds {
                let reason = Reason::code(code::CHECK_FAILED)
                    .with("round", &round)
                    .with("rounds", &rounds)
                    .caused(reason.clone());
                return notify(
                    State::Blocked {
                        reason,
                        round,
                        session: Some(session),
                    },
                    Milestone::Blocked,
                );
            }
            let next = round + 1;
            let text = format!(
                "The phase's check did not pass ({}). This is round {next} of {rounds}. Fix what the end of its log shows, then end your last message with the line {COMPLETE} again.\n\n<check_log_tail>\n{tail}\n</check_log_tail>",
                reason.for_model()
            );
            Next {
                state: State::Running {
                    attempt,
                    round: next,
                    session: Some(session),
                },
                effects: vec![Effect::Prompt { attempt, text }],
            }
        },
    }
}
