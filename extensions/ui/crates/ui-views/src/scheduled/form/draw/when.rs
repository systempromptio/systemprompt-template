//! When the routine runs: the trigger as a row of chips, then the fields
//! that trigger takes (a time, days, a day of the month, a cadence, a cron
//! or one moment), the zone and the next runs.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{problem_line, problem_text, say, section};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::schedule::{IntervalUnit, RoutineTrigger};
use crate::scheduled::form::validate::{Found, RoutineFormField, pick};
use crate::scheduled::form::words::{RoutineFormWords as W, one};

pub(super) const fn trigger_word(trigger: RoutineTrigger) -> W {
    match trigger {
        RoutineTrigger::Manual => W::TriggerManual,
        RoutineTrigger::Daily => W::TriggerDaily,
        RoutineTrigger::Weekdays => W::TriggerWeekdays,
        RoutineTrigger::Weekly => W::TriggerWeekly,
        RoutineTrigger::Monthly => W::TriggerMonthly,
        RoutineTrigger::Interval => W::TriggerInterval,
        RoutineTrigger::Cron => W::TriggerCron,
        RoutineTrigger::Once => W::TriggerOnce,
    }
}

const DAYS: [W; 7] = [
    W::Sunday,
    W::Monday,
    W::Tuesday,
    W::Wednesday,
    W::Thursday,
    W::Friday,
    W::Saturday,
];

fn chips(t: &Tokens, (key, label): (&str, &str)) -> El {
    row()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
}

fn chip<S: RoutineFormHost>(
    t: &Tokens,
    (key, label): (String, &str),
    (on, size): (bool, SizeClass),
    intent: I,
) -> El {
    Chip::new(key, label.to_owned())
        .size(ChipSize::Md)
        .size_class(size)
        .selected(on)
        .on_press(move |s: &mut S| dispatch(s, intent.clone()))
        .build(t)
}

fn triggers<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    chips(t, ("routine-triggers", say(l, W::When))).children(RoutineTrigger::ALL.iter().map(
        |trigger| {
            let key = format!(
                "routine-trigger-{}",
                RoutineTrigger::ALL
                    .iter()
                    .position(|x| x == trigger)
                    .unwrap_or(0)
            );
            chip::<S>(
                t,
                (key, say(l, trigger_word(*trigger))),
                (form.trigger == *trigger, size),
                I::SetTrigger(*trigger),
            )
        },
    ))
}

fn days<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    chips(t, ("routine-days", say(l, W::Days)))
        .role("group")
        .children(DAYS.iter().enumerate().map(|(i, word)| {
            chip::<S>(
                t,
                (format!("routine-day-{i}"), say(l, *word)),
                (form.days[i], size),
                I::ToggleDay(i),
            )
        }))
}

fn time<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm) -> El {
    let l = form.locale;
    TextFieldProps::new("routine-time", say(l, W::Time))
        .hint(say(l, W::TimeHint))
        .disabled(form.saving)
        .view(t, &form.time, |s: &mut S| &mut s.routine_form().time)
}

fn interval<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    let every = TextFieldProps::new("routine-every", say(l, W::Every))
        .disabled(form.saving)
        .view(t, &form.every, |s: &mut S| &mut s.routine_form().every);
    let units = chips(t, ("routine-unit", say(l, W::Every)))
        .child(chip::<S>(
            t,
            ("routine-unit-minutes".to_owned(), say(l, W::Minutes)),
            (form.unit == IntervalUnit::Minutes, size),
            I::SetUnit(IntervalUnit::Minutes),
        ))
        .child(chip::<S>(
            t,
            ("routine-unit-hours".to_owned(), say(l, W::Hours)),
            (form.unit == IntervalUnit::Hours, size),
            I::SetUnit(IntervalUnit::Hours),
        ));
    col()
        .key("routine-interval")
        .w_full()
        .gap(t.layout.space.xs)
        .child(every)
        .child(units)
}

fn cron<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm) -> El {
    let l = form.locale;
    TextFieldProps::new("routine-cron", say(l, W::Cron))
        .hint(say(l, W::CronHint))
        .placeholder("0 9 * * 1-5")
        .disabled(form.saving)
        .view(t, &form.cron, |s: &mut S| &mut s.routine_form().cron)
}

fn detail<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> Vec<El> {
    let l = form.locale;
    let day = || {
        TextFieldProps::new("routine-month-day", say(l, W::Day))
            .disabled(form.saving)
            .view(t, &form.day, |s: &mut S| &mut s.routine_form().day)
    };
    let mut fields = match form.trigger {
        RoutineTrigger::Manual | RoutineTrigger::Daily | RoutineTrigger::Weekdays => Vec::new(),
        RoutineTrigger::Weekly => vec![days::<S>(t, form, size)],
        RoutineTrigger::Monthly => vec![day()],
        RoutineTrigger::Interval => vec![interval::<S>(t, form, size)],
        RoutineTrigger::Cron => vec![cron::<S>(t, form)],
        RoutineTrigger::Once => vec![super::zone::once::<S>(t, form, size)],
    };
    if form.trigger.at_a_time() {
        fields.push(time::<S>(t, form));
    }
    fields
}

fn equivalent(t: &Tokens, form: &RoutineForm, size: SizeClass, l: Locale) -> Option<El> {
    if form.trigger == RoutineTrigger::Cron {
        return None;
    }
    let cron = form.cron_text()?;
    let words = one(W::CronEquivalent, l, ("cron", &cron));
    Some(
        typography::mono(t, size, words.clone())
            .key("routine-cron-equivalent")
            .label(words),
    )
}

pub(super) fn when<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    found: &Found,
) -> El {
    let l = form.locale;
    let mut part = section(t, "when", say(l, W::When), size)
        .child(triggers::<S>(t, form, size))
        .children(detail::<S>(t, form, size));
    for field in [RoutineFormField::Schedule, RoutineFormField::Once] {
        if let Some(problem) = pick(found, field) {
            part = part.child(problem_line(
                t,
                &format!("routine-{field:?}").to_lowercase(),
                problem_text(l, &problem),
                size,
            ));
        }
    }
    if let Some(line) = equivalent(t, form, size, l) {
        part = part.child(line);
    }
    if form.trigger.repeats() {
        part = part
            .child(super::zone::zone::<S>(t, form, size))
            .child(super::zone::preview(t, form, size));
    }
    part
}
