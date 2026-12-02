//! A routine's status chip: the first state that applies wins, as Dynwork's
//! `routineStatus` decides it.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::scheduled::model::{RoutineRow, RoutineRunState, RoutineState};
use crate::scheduled::strings::{SchedulePreset, ScheduledWords as W, preset_of, word};

/// What a routine's chip says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoutineStatus {
    Active,
    Paused,
    Invalid,
    Finished,
    CannotRun,
    Queued,
    Running,
    Failing,
    Manual,
}

#[must_use]
pub fn routine_status(row: &RoutineRow) -> RoutineStatus {
    let last = row.last.map(|l| l.state);
    match row.state {
        RoutineState::Error => return RoutineStatus::CannotRun,
        RoutineState::Finished => return RoutineStatus::Finished,
        RoutineState::Paused => return RoutineStatus::Paused,
        RoutineState::Active => {},
    }
    if row
        .schedule
        .as_ref()
        .is_some_and(|s| preset_of(&s.cron) == SchedulePreset::Invalid)
    {
        return RoutineStatus::Invalid;
    }
    match last {
        Some(RoutineRunState::Queued) => RoutineStatus::Queued,
        Some(RoutineRunState::Running) => RoutineStatus::Running,
        Some(s) if s.is_broken() => RoutineStatus::Failing,
        _ if row.schedule.is_none() => RoutineStatus::Manual,
        _ => RoutineStatus::Active,
    }
}

#[must_use]
pub const fn status_key(status: RoutineStatus) -> W {
    match status {
        RoutineStatus::Active => W::StatusActive,
        RoutineStatus::Paused => W::StatusPaused,
        RoutineStatus::Invalid => W::StatusInvalid,
        RoutineStatus::Finished => W::StatusFinished,
        RoutineStatus::CannotRun => W::StatusError,
        RoutineStatus::Queued => W::StatusQueued,
        RoutineStatus::Running => W::StatusRunning,
        RoutineStatus::Failing => W::StatusFailing,
        RoutineStatus::Manual => W::StatusManual,
    }
}

#[must_use]
pub const fn status_tone(status: RoutineStatus) -> ChipTone {
    match status {
        RoutineStatus::Active => ChipTone::Success,
        RoutineStatus::Invalid | RoutineStatus::CannotRun | RoutineStatus::Failing => {
            ChipTone::Danger
        },
        RoutineStatus::Queued | RoutineStatus::Running => ChipTone::Info,
        RoutineStatus::Paused | RoutineStatus::Finished | RoutineStatus::Manual => {
            ChipTone::Neutral
        },
    }
}

#[must_use]
pub const fn run_tone(state: RoutineRunState) -> ChipTone {
    match state {
        RoutineRunState::Ok => ChipTone::Success,
        RoutineRunState::Late => ChipTone::Warning,
        RoutineRunState::Failed | RoutineRunState::Blocked => ChipTone::Danger,
        RoutineRunState::Queued | RoutineRunState::Running => ChipTone::Info,
        RoutineRunState::Missed | RoutineRunState::Skipped | RoutineRunState::Cancelled => {
            ChipTone::Neutral
        },
    }
}

pub fn status_chip(
    t: &Tokens,
    key: String,
    row: &RoutineRow,
    (size, l): (SizeClass, Locale),
) -> El {
    let status = routine_status(row);
    Chip::new(key, word(l, status_key(status)))
        .tone(status_tone(status))
        .size_class(size)
        .build(t)
}
