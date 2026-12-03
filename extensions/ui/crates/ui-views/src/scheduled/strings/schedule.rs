//! A routine's schedule in words: a five-field cron read as one of the
//! shapes the form writes (daily, weekdays, days of the week, a day of the
//! month), any other valid cron as itself, in the zone it reads its hours in.
//! The cron is judged and read by the form's own reader, so the list never
//! says a schedule does not run while the form previews its runs.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ScheduledWords as W;
use crate::scheduled::form::{PresetRead, RoutineTrigger, cron_fault, preset_of as form_preset};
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

// Why: one reader for the list and the form: a cron the form's check
// refuses never runs, and the shapes the form writes read back as words.
#[must_use]
pub fn preset_of(cron: &str) -> SchedulePreset {
    if cron_fault(cron).is_some() {
        return SchedulePreset::Invalid;
    }
    let read = form_preset(cron, &PresetRead::default());
    let time = read.time;
    match read.trigger {
        RoutineTrigger::Daily => SchedulePreset::Daily { time },
        RoutineTrigger::Weekdays => SchedulePreset::Weekdays { time },
        RoutineTrigger::Weekly => SchedulePreset::Weekly {
            time,
            days: (0..7u8).filter(|d| read.days[usize::from(*d)]).collect(),
        },
        RoutineTrigger::Monthly => SchedulePreset::Monthly {
            time,
            day: read.day,
        },
        RoutineTrigger::Manual
        | RoutineTrigger::Interval
        | RoutineTrigger::Cron
        | RoutineTrigger::Once => SchedulePreset::Custom,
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
            schedule_words(Locale::En, Some(&at("0 9 1-7 * 1"))),
            "Custom schedule (0 9 1-7 * 1) (Europe/Madrid)"
        );
    }

    #[test]
    fn a_cron_the_form_accepts_is_never_listed_as_not_running() {
        assert_eq!(preset_of("0 9 * * MON-FRI"), SchedulePreset::Custom);
        assert_eq!(preset_of("0 9 * JAN *"), SchedulePreset::Custom);
        assert_eq!(preset_of("0 9 31 2 *"), SchedulePreset::Invalid);
    }
}
