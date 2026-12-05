//! The sidebar: the open project's sessions, roots newest first with each
//! parent's subagent children under it, grouped by day and filtered by a
//! search, and what to show when no row is listed.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use chrono::NaiveDate;
use systemprompt::identifiers::engine::SessionId;
use systemprompt::models::sessions::ExecutionMode;

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// The day group a session falls in, by its last update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayBucket {
    Today,
    Yesterday,
    PreviousWeek,
    PreviousMonth,
    Older,
}

#[must_use]
pub fn bucket(today: NaiveDate, day: NaiveDate) -> DayBucket {
    match (today - day).num_days() {
        i64::MIN..=0 => DayBucket::Today,
        1 => DayBucket::Yesterday,
        2..=7 => DayBucket::PreviousWeek,
        8..=30 => DayBucket::PreviousMonth,
        _ => DayBucket::Older,
    }
}

/// What the sidebar shows when it lists no session row: `Loading` while the
/// project's sessions are still being read, then `NoSessions`, or
/// `NoMatches` when a search hides them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyList {
    Loading,
    NoSessions,
    NoMatches,
}

#[must_use]
pub fn empty_list(loading: bool, query: &str) -> EmptyList {
    if loading {
        EmptyList::Loading
    } else if query.trim().is_empty() {
        EmptyList::NoSessions
    } else {
        EmptyList::NoMatches
    }
}

/// The shape of the list: a day header or a session at a depth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionRow {
    Header(DayBucket),
    Session {
        id: SessionId,
        depth: u8,
        has_children: bool,
        expanded: bool,
    },
}

/// One session row with what the sidebar draws on it.
///
/// `title` is `None` when
/// empty (the surface names it untitled); `busy` while a run is in flight;
/// `last_activity` is the last update in milliseconds since the epoch, when
/// known; `notice` marks a session whose last run failed or that holds a
/// reply the person has not opened (a failure is shown over unread); `mode`
/// is the execution mode it runs in, when the list knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEntry {
    pub id: SessionId,
    pub title: Option<String>,
    pub depth: u8,
    pub has_children: bool,
    pub expanded: bool,
    pub selected: bool,
    pub busy: bool,
    pub last_activity: Option<i64>,
    pub notice: Option<RowNotice>,
    pub mode: Option<ExecutionMode>,
}

/// What a session row calls attention to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowNotice {
    Unread,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarRow {
    Header(DayBucket),
    Session(SessionEntry),
}

/// The sidebar's list: its rows, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarModel {
    Rows(Vec<SidebarRow>),
    Empty(EmptyList),
}

impl ScreenStates for SidebarModel {
    const STATES: &'static [ScreenState] =
        &[ScreenState::Loading, ScreenState::Empty, ScreenState::Ready];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Empty(EmptyList::Loading) => ScreenState::Loading,
            Self::Empty(EmptyList::NoSessions | EmptyList::NoMatches) => ScreenState::Empty,
            Self::Rows(_) => ScreenState::Ready,
        }
    }
}
