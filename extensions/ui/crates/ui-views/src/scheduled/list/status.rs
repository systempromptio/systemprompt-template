//! A routine's status chip: the first state that applies wins, as Dynwork's
//! `routineStatus` decides it.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use systemprompt_ui_sections::scheduled::list::{RoutineStatus, routine_status};

use crate::scheduled::model::{RoutineRow, RoutineRunState};
use crate::scheduled::strings::{ScheduledWords as W, word};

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
