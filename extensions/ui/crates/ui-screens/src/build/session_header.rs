//! The session header built from the engine store's session and the run
//! status; the model itself is `systemprompt_screens::session_header`.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_engine::run::RunStatus;
use systemprompt_models::session::{DiffSummary, Session};
pub use systemprompt_screens::session_header::{
    ChangeSummary, HeaderState, RunPhase, SessionHeader,
};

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
pub const fn change_summary(summary: DiffSummary) -> ChangeSummary {
    ChangeSummary {
        additions: summary.additions,
        deletions: summary.deletions,
        files: summary.files,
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
            changes: change_summary(session.summary),
            reverted: session.revert.is_some(),
            child: session.is_child(),
            failed,
        }),
        (false, None) => HeaderState::Loading,
        (true, None) => HeaderState::Missing,
    }
}
