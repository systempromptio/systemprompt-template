//! The session header built from the engine store's session and the run
//! status; the model itself is `crate::session_header`.

pub use crate::session_header::{DiffSummary, HeaderState, RunPhase, SessionHeader};
use systemprompt::engine::run::RunStatus;
use systemprompt_models::session::Session;

#[must_use]
pub const fn run_phase(status: &RunStatus) -> RunPhase {
    match status {
        RunStatus::Idle => RunPhase::Idle,
        RunStatus::Busy => RunPhase::Busy,
        RunStatus::Retry {
            attempt, next_ms, ..
        } => RunPhase::Retry {
            attempt: *attempt,
            next_ms: *next_ms,
        },
    }
}

#[must_use]
pub fn header_state(
    loaded: bool,
    session: Option<&Session>,
    status: &RunStatus,
    failed: bool,
) -> HeaderState {
    match (loaded, session) {
        (_, Some(session)) => HeaderState::Ready(SessionHeader {
            title: Some(session.title.trim())
                .filter(|title| !title.is_empty())
                .map(str::to_owned),
            run: run_phase(status),
            changes: session.summary,
            reverted: session.revert.is_some(),
            child: session.is_child(),
            failed,
        }),
        (false, None) => HeaderState::Loading,
        (true, None) => HeaderState::Missing,
    }
}
