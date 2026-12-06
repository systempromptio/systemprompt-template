//! What a phase's `phase.md` keeps of its state, and the state it stands
//! for after a restart. The attempt is 0: no runner owns it yet.

use systemprompt_device_members::routines::plans::PhaseStatus;

use super::{PERMISSION_DETAIL, State, WaitReason};
use crate::reason::Reason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskPlace {
    pub status: PhaseStatus,
    pub round: Option<u32>,
    pub session: Option<String>,
}

pub fn from_disk(
    status: Option<PhaseStatus>,
    round: Option<u32>,
    session: Option<String>,
    hint: Option<WaitReason>,
) -> State {
    let round = round.unwrap_or(0);
    match (status.unwrap_or_default(), session) {
        (PhaseStatus::Running, session) => State::Running {
            attempt: 0,
            round,
            session,
        },
        (PhaseStatus::Verifying, Some(session)) => State::Verifying {
            attempt: 0,
            round,
            session,
        },
        (PhaseStatus::Verifying, None) => State::Running {
            attempt: 0,
            round,
            session: None,
        },
        (PhaseStatus::Waiting, Some(session)) if hint == Some(WaitReason::Permission) => {
            State::Waiting {
                reason: WaitReason::Permission,
                detail: PERMISSION_DETAIL.to_owned(),
                message: None,
                attempt: Some(0),
                round,
                session: Some(session),
            }
        },
        (PhaseStatus::Waiting, session) => {
            let reason = if session.is_none() || hint == Some(WaitReason::Decision) {
                WaitReason::Decision
            } else {
                WaitReason::Check
            };
            State::Waiting {
                reason,
                detail: String::new(),
                message: None,
                attempt: None,
                round,
                session,
            }
        },
        (PhaseStatus::Person, _) => State::Person,
        (PhaseStatus::Interrupted, Some(session)) => State::Interrupted { round, session },
        (PhaseStatus::Done, _) => State::Done { round },
        (PhaseStatus::Blocked, session) => State::Blocked {
            reason: Reason::plain(""),
            round,
            session,
        },
        (PhaseStatus::Cancelled | PhaseStatus::Skipped, _) => State::Cancelled,
        (PhaseStatus::Pending | PhaseStatus::Interrupted, _) => State::Pending,
    }
}

pub fn to_disk(state: &State) -> DiskPlace {
    let status = match state {
        State::Pending => PhaseStatus::Pending,
        State::Running { .. } => PhaseStatus::Running,
        State::Verifying { .. } => PhaseStatus::Verifying,
        State::Waiting { .. } => PhaseStatus::Waiting,
        State::Person => PhaseStatus::Person,
        State::Interrupted { .. } => PhaseStatus::Interrupted,
        State::Done { .. } => PhaseStatus::Done,
        State::Blocked { .. } => PhaseStatus::Blocked,
        State::Cancelled => PhaseStatus::Cancelled,
    };
    let round = match state {
        State::Pending | State::Person | State::Cancelled => None,
        other => Some(other.round()),
    };
    let session = match state {
        State::Done { .. } => None,
        other => other.session().map(str::to_owned),
    };
    DiskPlace {
        status,
        round,
        session,
    }
}
