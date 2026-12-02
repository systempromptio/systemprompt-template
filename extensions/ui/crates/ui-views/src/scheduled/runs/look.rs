//! How a run reads: its state as a word and a chip tone, what started it,
//! and how long it took, in the page's language.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::words::RunViewWords as W;
use super::{RunTrigger, ScheduledRunRow, ScheduledRunState};
use crate::governance::ago_in;

pub(super) const fn state_word(state: ScheduledRunState) -> W {
    use ScheduledRunState as S;
    match state {
        S::Queued => W::StateQueued,
        S::Running => W::StateRunning,
        S::Waiting => W::StateWaiting,
        S::Asking => W::StateAsking,
        S::Done => W::StateDone,
        S::Late => W::StateLate,
        S::Failed => W::StateFailed,
        S::Blocked => W::StateBlocked,
        S::Missed => W::StateMissed,
        S::Skipped => W::StateSkipped,
        S::Cancelled => W::StateCancelled,
    }
}

const fn tone(state: ScheduledRunState) -> ChipTone {
    use ScheduledRunState as S;
    match state {
        S::Queued | S::Running => ChipTone::Info,
        S::Waiting | S::Asking | S::Late => ChipTone::Warning,
        S::Done => ChipTone::Success,
        S::Failed | S::Blocked | S::Missed => ChipTone::Danger,
        S::Skipped | S::Cancelled => ChipTone::Neutral,
    }
}

const fn trigger_word(trigger: RunTrigger) -> W {
    match trigger {
        RunTrigger::Schedule => W::TriggerSchedule,
        RunTrigger::Manual => W::TriggerManual,
        RunTrigger::CatchUp => W::TriggerCatchUp,
        RunTrigger::Once => W::TriggerOnce,
        RunTrigger::Event => W::TriggerEvent,
        RunTrigger::Retry => W::TriggerRetry,
    }
}

pub(super) fn state_chip(
    t: &Tokens,
    key: &str,
    state: ScheduledRunState,
    size: SizeClass,
    l: Locale,
) -> El {
    Chip::new(key.to_owned(), state_word(state).text(l))
        .tone(tone(state))
        .size_class(size)
        .build(t)
}

pub(super) fn duration(l: Locale, seconds: u64) -> String {
    let minutes = seconds / 60;
    if minutes == 0 {
        return W::DurationShort.text(l).to_owned();
    }
    if minutes < 60 {
        return W::DurationMinutes.say(l, &[("minutes", &minutes.to_string())]);
    }
    W::DurationHours.say(
        l,
        &[
            ("hours", &(minutes / 60).to_string()),
            ("minutes", &(minutes % 60).to_string()),
        ],
    )
}

/// The run's timing and cause in one line: what started it, when, how long
/// it took, which retry it is and why it stands where it does.
pub(super) fn timing(row: &ScheduledRunRow, l: Locale) -> String {
    let mut parts = vec![trigger_word(row.trigger).text(l).to_owned()];
    parts.push(row.started.map_or_else(
        || W::NotStarted.text(l).to_owned(),
        |ago| W::Started.say(l, &[("ago", &ago_in(l, ago))]),
    ));
    if let Some(seconds) = row.took_seconds {
        parts.push(W::Took.say(l, &[("duration", &duration(l, seconds))]));
    }
    if let Some(attempt) = row.attempt {
        parts.push(W::Attempt.say(l, &[("attempt", &attempt.to_string())]));
    }
    if let Some(reason) = &row.reason {
        parts.push(reason.clone());
    }
    parts.join(", ")
}

/// The words a screen reader hears for a run's row.
pub(super) fn spoken(row: &ScheduledRunRow, l: Locale) -> String {
    let mut parts = Vec::new();
    if row.unread {
        parts.push(W::Unread.text(l).to_owned());
    }
    parts.push(row.title.clone());
    if let Some(routine) = &row.routine {
        parts.push(routine.clone());
    }
    parts.push(state_word(row.state).text(l).to_owned());
    parts.push(timing(row, l));
    parts.join(", ")
}
