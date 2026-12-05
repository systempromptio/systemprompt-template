//! The session header: the open session's title, run state and change
//! summary.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// The run as the header shows it; `Retry` waits `next_ms` for the next
/// attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunPhase {
    Idle,
    Busy,
    Retry { attempt: u32, next_ms: u64 },
}

/// Whether there is a session to describe: `Loading` while it is still read,
/// `Missing` once read and absent (deleted or never there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderState {
    Loading,
    Missing,
    Ready(SessionHeader),
}

/// The open session's header.
///
/// `title` is `None` when empty (the surface names
/// it untitled); `reverted` while a revert hides later messages; `child` for a
/// subagent run; `failed` when the last run ended in a failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHeader {
    pub title: Option<String>,
    pub run: RunPhase,
    pub changes: ChangeSummary,
    pub reverted: bool,
    pub child: bool,
    pub failed: bool,
}

/// Lines and files a session changed, shown beside its title.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChangeSummary {
    pub additions: u64,
    pub deletions: u64,
    pub files: u64,
}

impl ScreenStates for HeaderState {
    const STATES: &'static [ScreenState] = &[
        ScreenState::Loading,
        ScreenState::Empty,
        ScreenState::Streaming,
        ScreenState::Ready,
    ];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Loading => ScreenState::Loading,
            Self::Missing => ScreenState::Empty,
            Self::Ready(header) => match header.run {
                RunPhase::Idle => ScreenState::Ready,
                RunPhase::Busy | RunPhase::Retry { .. } => ScreenState::Streaming,
            },
        }
    }
}
