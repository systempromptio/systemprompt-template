//! The states and effects every transition builds.

use super::super::{Effect, Milestone, Next, PERMISSION_DETAIL, State, WaitReason};
use crate::reason::{Reason, code};

pub(super) fn same(state: &State) -> Next {
    Next {
        state: state.clone(),
        effects: Vec::new(),
    }
}

pub(super) const fn bare(state: State) -> Next {
    Next {
        state,
        effects: Vec::new(),
    }
}

pub(super) fn asking(attempt: u64, round: u32, session: String) -> State {
    State::Waiting {
        reason: WaitReason::Permission,
        detail: PERMISSION_DETAIL.to_owned(),
        message: None,
        attempt: Some(attempt),
        round,
        session: Some(session),
    }
}

pub(super) fn working(state: &State) -> Option<State> {
    match state {
        State::Waiting {
            reason: WaitReason::Permission,
            attempt: Some(attempt),
            round,
            session: Some(session),
            ..
        } => Some(State::Running {
            attempt: *attempt,
            round: *round,
            session: Some(session.clone()),
        }),
        _ => None,
    }
}

pub(super) fn blocked(reason: Reason, state: &State) -> Next {
    notify(
        State::Blocked {
            reason,
            round: state.round(),
            session: state.session().map(str::to_owned),
        },
        Milestone::Blocked,
    )
}

pub(super) fn notify(state: State, milestone: Milestone) -> Next {
    Next {
        state,
        effects: vec![Effect::Notify(milestone)],
    }
}

pub(super) fn wait_decision(question: &str, round: u32, session: Option<String>) -> State {
    State::Waiting {
        reason: WaitReason::Decision,
        detail: question.to_owned(),
        message: None,
        attempt: None,
        round,
        session,
    }
}

pub(super) fn failure(detail: Option<&str>) -> Reason {
    let cause = detail.map_or_else(|| Reason::code(code::NO_REASON), Reason::plain);
    Reason::code(code::SESSION_FAILED).caused(cause)
}

pub(super) fn verify(attempt: u64, round: u32, session: Option<String>) -> Next {
    session.map_or_else(
        || open(attempt, round.max(1)),
        |session| Next {
            state: State::Verifying {
                attempt,
                round,
                session,
            },
            effects: vec![Effect::Verify { attempt, round }],
        },
    )
}

pub(super) fn open(attempt: u64, round: u32) -> Next {
    Next {
        state: State::Running {
            attempt,
            round,
            session: None,
        },
        effects: vec![Effect::Open { attempt }],
    }
}
