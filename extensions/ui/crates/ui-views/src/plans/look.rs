//! How a plan reads: its standing and each phase's status as words and
//! chip tones, who does a phase and how it is checked, and the press every
//! plan view draws.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::words::PlanWords as W;
use super::{PlanCheck, PlanExecutor, PlanLevel, PlanStanding, PlanStep, PlanStepStatus};
use crate::governance::touch_height;

pub(super) const fn standing_word(standing: PlanStanding) -> W {
    match standing {
        PlanStanding::Draft => W::StateDraft,
        PlanStanding::Cancelled => W::StateCancelled,
        PlanStanding::Finished => W::StateFinished,
        PlanStanding::Blocked => W::StateBlocked,
        PlanStanding::Waiting => W::StateWaiting,
        PlanStanding::Running => W::StateRunning,
        PlanStanding::Paused => W::StatePaused,
        PlanStanding::Active => W::StateActive,
    }
}

const fn standing_tone(standing: PlanStanding) -> ChipTone {
    match standing {
        PlanStanding::Draft | PlanStanding::Cancelled | PlanStanding::Paused => ChipTone::Neutral,
        PlanStanding::Finished => ChipTone::Success,
        PlanStanding::Blocked => ChipTone::Danger,
        PlanStanding::Waiting => ChipTone::Warning,
        PlanStanding::Running | PlanStanding::Active => ChipTone::Info,
    }
}

pub(super) const fn status_word(status: PlanStepStatus) -> W {
    use PlanStepStatus as P;
    match status {
        P::Pending => W::StatusPending,
        P::Running => W::StatusRunning,
        P::Verifying => W::StatusVerifying,
        P::Waiting => W::StatusWaiting,
        P::Person => W::StatusPerson,
        P::Interrupted => W::StatusInterrupted,
        P::Done => W::StatusDone,
        P::Blocked => W::StatusBlocked,
        P::Cancelled => W::StatusCancelled,
        P::Skipped => W::StatusSkipped,
    }
}

const fn status_tone(status: PlanStepStatus) -> ChipTone {
    use PlanStepStatus as P;
    match status {
        P::Pending | P::Cancelled | P::Skipped => ChipTone::Neutral,
        P::Running | P::Verifying => ChipTone::Info,
        P::Waiting | P::Person | P::Interrupted => ChipTone::Warning,
        P::Done => ChipTone::Success,
        P::Blocked => ChipTone::Danger,
    }
}

pub(super) const fn level_word(level: PlanLevel) -> W {
    match level {
        PlanLevel::Simple => W::LevelSimple,
        PlanLevel::Medium => W::LevelMedium,
        PlanLevel::High => W::LevelHigh,
    }
}

pub(super) fn standing_chip(
    t: &Tokens,
    key: &str,
    standing: PlanStanding,
    size: SizeClass,
    l: Locale,
) -> El {
    Chip::new(key.to_owned(), standing_word(standing).text(l))
        .tone(standing_tone(standing))
        .size_class(size)
        .build(t)
}

pub(super) fn status_chip(
    t: &Tokens,
    key: &str,
    status: PlanStepStatus,
    size: SizeClass,
    l: Locale,
) -> El {
    Chip::new(key.to_owned(), status_word(status).text(l))
        .tone(status_tone(status))
        .size_class(size)
        .build(t)
}

/// Who does the phase, how it is checked, its round, time and files.
pub(super) fn step_facts(step: &PlanStep, l: Locale) -> String {
    let who = match &step.executor {
        PlanExecutor::Agent { model } => W::WillAgent.say(l, &[("model", model.as_str())]),
        PlanExecutor::Here => W::WillHere.text(l).to_owned(),
        PlanExecutor::Person { name: Some(name) } => {
            W::WillPerson.say(l, &[("name", name.as_str())])
        },
        PlanExecutor::Person { name: None } => W::WillAnyone.text(l).to_owned(),
    };
    let check = match &step.check {
        PlanCheck::Command { run } => W::CheckCommand.say(l, &[("run", run.as_str())]),
        PlanCheck::Ai => W::CheckAi.text(l).to_owned(),
        PlanCheck::Person => W::CheckPerson.text(l).to_owned(),
        PlanCheck::Unchecked => W::CheckNone.text(l).to_owned(),
    };
    let mut parts = vec![who, check];
    if let Some((round, rounds)) = step.round {
        parts.push(W::RoundOf.say(
            l,
            &[
                ("round", &round.to_string()),
                ("rounds", &rounds.to_string()),
            ],
        ));
    }
    if let Some(minutes) = step.minutes {
        parts.push(W::Minutes.say(l, &[("minutes", &minutes.to_string())]));
    }
    if step.files > 0 {
        parts.push(W::Files.say(l, &[("count", &step.files.to_string())]));
    }
    parts.join(", ")
}

pub(super) fn press<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, busy): (bool, bool),
    size: SizeClass,
    (send, intent): (fn(&mut S, I), I),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled || busy)
        .busy(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}
