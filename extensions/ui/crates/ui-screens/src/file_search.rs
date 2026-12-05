//! The file search a mention picker runs: the files that match a query, the
//! characters of each path that matched, and whether the list was cut.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::ops::Range;

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// One file that matched. `matched` holds byte ranges of `path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMatch {
    pub path: String,
    pub directory: bool,
    pub matched: Vec<Range<usize>>,
}

/// A search's answer; `truncated` when more files matched than were listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileResults {
    pub query: String,
    pub matches: Vec<FileMatch>,
    pub truncated: bool,
}

/// The search as the picker shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSearch {
    Searching { query: String },
    Done(FileResults),
}

impl ScreenStates for FileSearch {
    const STATES: &'static [ScreenState] = &[
        ScreenState::Loading,
        ScreenState::Empty,
        ScreenState::Partial,
        ScreenState::Ready,
    ];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Searching { .. } => ScreenState::Loading,
            Self::Done(results) if results.matches.is_empty() => ScreenState::Empty,
            Self::Done(results) if results.truncated => ScreenState::Partial,
            Self::Done(_) => ScreenState::Ready,
        }
    }
}
