//! What an empty session offers before the first prompt: starting points the
//! instance or the project suggests.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// Where a suggestion came from, so the surface can group and mark it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SuggestionSource {
    Instance,
    Project,
    Recent,
}

/// One starting point: the prompt it submits, or the slash command it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuggestionAction {
    Prompt(String),
    Command { name: String, arguments: String },
}

/// One suggestion the empty session shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub source: SuggestionSource,
    pub label: String,
    pub action: SuggestionAction,
}

/// The empty session's suggestions: `Loading` while they are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Suggestions {
    Loading,
    Ready(Vec<Suggestion>),
}

impl ScreenStates for Suggestions {
    const STATES: &'static [ScreenState] =
        &[ScreenState::Loading, ScreenState::Empty, ScreenState::Ready];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Loading => ScreenState::Loading,
            Self::Ready(list) if list.is_empty() => ScreenState::Empty,
            Self::Ready(_) => ScreenState::Ready,
        }
    }
}
