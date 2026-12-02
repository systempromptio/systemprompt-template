//! A routine's schedule in words: a five-field cron read as one of the
//! shapes the form writes (daily, weekdays, days of the week, a day of the
//! month), any other valid cron as itself, in the zone it reads its hours in.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ScheduledWords as W;
use crate::scheduled::model::CronSchedule;

/// The shapes a cron is read as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulePreset {
    Daily { time: String },
    Weekdays { time: String },
    Weekly { time: String, days: Vec<u8> },
    Monthly { time: String, day: u8 },
    Custom,
    Invalid,
}

fn number(field: &str, max: u32) -> Option<u32> {
    field.parse::<u32>().ok().filter(|n| *n <= max)
}

// Why: each field is `*`, a number, a range, a list or a step over those,
// with every number inside the field's bounds.
fn valid(field: &str, (low, high): (u32, u32)) -> bool {
    field.split(',').all(|part| {
        let (base, step) = part.split_once('/').unwrap_or((part, "1"));
        let step_ok = step.parse::<u32>().is_ok_and(|s| s > 0);
        let base_ok = base == "*"
            || base.split_once('-').map_or_else(
                || number(base, high).is_some_and(|n| n >= low),
                |(a, b)| {
                    matches!((number(a, high), number(b, high)), (Some(a), Some(b)) if a >= low && a <= b)
                },
            );
        step_ok && base_ok
    })
}

const BOUNDS: [(u32, u32); 5] = [(0, 59), (0, 23), (1, 31), (1, 12), (0, 7)];

fn clock(minute: &str, hour: &str) -> Option<String> {
    Some(format!(
        "{:02}:{:02}",
        number(hour, 23)?,
        number(minute, 59)?
    ))
}

fn weekly(field: &str) -> Option<Vec<u8>> {
    let mut days = field
        .split(',')
        .map(|d| number(d, 7).and_then(|n| u8::try_from(n % 7).ok()))
        .collect::<Option<Vec<u8>>>()?;
    days.sort_unstable();
    days.dedup();
    Some(days)
}

#[must_use]
pub fn preset_of(cron: &str) -> SchedulePreset {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let [minute, hour, day, month, week] = fields.as_slice() else {
        return SchedulePreset::Invalid;
    };
    if !fields.iter().zip(BOUNDS).all(|(f, b)| valid(f, b)) {
        return SchedulePreset::Invalid;
    }
    let Some(time) = clock(minute, hour) else {
        return SchedulePreset::Custom;
    };
    match (*day, *month, *week) {
        ("*", "*", "*") => SchedulePreset::Daily { time },
        ("*", "*", "1-5") => SchedulePreset::Weekdays { time },
        ("*", "*", w) => weekly(w).map_or(SchedulePreset::Custom, |days| SchedulePreset::Weekly {
            time,
            days,
        }),
        (d, "*", "*") => number(d, 31)
            .filter(|n| *n >= 1)
            .and_then(|n| u8::try_from(n).ok())
            .map_or(SchedulePreset::Custom, |day| SchedulePreset::Monthly {
                time,
                day,
            }),
        _ => SchedulePreset::Custom,
    }
}

const fn day_key(day: u8) -> W {
    match day {
        1 => W::Day1,
        2 => W::Day2,
        3 => W::Day3,
        4 => W::Day4,
        5 => W::Day5,
        6 => W::Day6,
        _ => W::Day0,
    }
}

fn days_words(locale: Locale, days: &[u8]) -> String {
    let names: Vec<&str> = days.iter().map(|d| day_key(*d).text(locale)).collect();
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => W::And.say(locale, &[("first", &rest.join(", ")), ("last", last)]),
    }
}

fn plain(locale: Locale, cron: &str) -> String {
    match preset_of(cron) {
        SchedulePreset::Daily { time } => W::RepeatDaily.say(locale, &[("time", &time)]),
        SchedulePreset::Weekdays { time } => W::RepeatWeekdays.say(locale, &[("time", &time)]),
        SchedulePreset::Weekly { time, days } => W::RepeatDays.say(
            locale,
            &[("days", &days_words(locale, &days)), ("time", &time)],
        ),
        SchedulePreset::Monthly { time, day } => {
            W::RepeatMonthly.say(locale, &[("day", &day.to_string()), ("time", &time)])
        },
        SchedulePreset::Custom => W::RepeatCron.say(locale, &[("cron", cron.trim())]),
        SchedulePreset::Invalid => W::RepeatNever.text(locale).to_owned(),
    }
}

// Why: no schedule is a manual task; an invalid one says it does not run,
// with no zone, since it has no hours to read.
#[must_use]
pub fn schedule_words(locale: Locale, schedule: Option<&CronSchedule>) -> String {
    let Some(schedule) = schedule else {
        return W::RepeatNone.text(locale).to_owned();
    };
    if preset_of(&schedule.cron) == SchedulePreset::Invalid || schedule.zone.trim().is_empty() {
        return plain(locale, &schedule.cron);
    }
    W::InZone.say(
        locale,
        &[
            ("schedule", &plain(locale, &schedule.cron)),
            ("zone", schedule.zone.trim()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::{SchedulePreset, preset_of, schedule_words};
    use crate::scheduled::model::CronSchedule;
    use systemprompt_ui_components::locale::Locale;

    fn at(cron: &str) -> CronSchedule {
        CronSchedule {
            cron: cron.to_owned(),
            zone: "Europe/Madrid".to_owned(),
        }
    }

    #[test]
    fn the_form_shapes_read_back_as_words() {
        let en = Locale::En;
        assert_eq!(
            schedule_words(en, Some(&at("0 9 * * *"))),
            "Daily at 09:00 (Europe/Madrid)"
        );
        assert_eq!(
            schedule_words(en, Some(&at("30 8 * * 1-5"))),
            "Weekdays at 08:30 (Europe/Madrid)"
        );
        assert_eq!(
            schedule_words(en, Some(&at("0 7 * * 1,3,5"))),
            "Mondays, Wednesdays and Fridays at 07:00 (Europe/Madrid)"
        );
        assert_eq!(
            schedule_words(Locale::Es, Some(&at("15 6 1 * *"))),
            "El día 1 de cada mes a las 06:15 (Europe/Madrid)"
        );
        assert_eq!(schedule_words(en, None), "Only when you run it");
    }

    #[test]
    fn a_cron_outside_the_shapes_is_custom_and_a_broken_one_invalid() {
        assert_eq!(preset_of("*/15 * * * *"), SchedulePreset::Custom);
        assert_eq!(preset_of("0 25 * * *"), SchedulePreset::Invalid);
        assert_eq!(preset_of("0 9 * *"), SchedulePreset::Invalid);
        assert_eq!(
            preset_of("0 9 * * 0,7"),
            SchedulePreset::Weekly {
                time: "09:00".to_owned(),
                days: vec![0],
            }
        );
        assert_eq!(
            schedule_words(Locale::En, Some(&at("0 9 31 2 *"))),
            "Custom schedule (0 9 31 2 *) (Europe/Madrid)"
        );
    }
}
