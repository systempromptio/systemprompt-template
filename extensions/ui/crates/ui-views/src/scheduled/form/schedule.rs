//! A routine's schedule as the form writes it: the presets (every day,
//! weekdays, days of the week, a day of the month), a cadence of minutes
//! or hours, a hand-written cron and one moment, each turned into a
//! five-field cron in an IANA zone and read back, with what keeps a cron
//! from ever running and its next runs previewed in its zone.

use std::str::FromStr;
use std::sync::OnceLock;

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use croner::Cron;
use systemprompt_ui_components::date_time::zone;

/// What starts a routine: the person alone, a preset, a cadence, a cron
/// written by hand, or one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoutineTrigger {
    #[default]
    Manual,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    Interval,
    Cron,
    Once,
}

impl RoutineTrigger {
    pub const ALL: [Self; 8] = [
        Self::Manual,
        Self::Daily,
        Self::Weekdays,
        Self::Weekly,
        Self::Monthly,
        Self::Interval,
        Self::Cron,
        Self::Once,
    ];

    #[must_use]
    pub const fn repeats(self) -> bool {
        !matches!(self, Self::Manual | Self::Once)
    }

    #[must_use]
    pub const fn at_a_time(self) -> bool {
        matches!(
            self,
            Self::Daily | Self::Weekdays | Self::Weekly | Self::Monthly
        )
    }
}

/// The unit of a cadence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IntervalUnit {
    #[default]
    Minutes,
    Hours,
}

/// Why a cron cannot run, field by field as the server says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CronFault {
    Count,
    Minute,
    Hour,
    Day,
    Month,
    Weekday,
    Never,
}

/// A cron read back into the form's shapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetRead {
    pub trigger: RoutineTrigger,
    pub time: String,
    pub days: [bool; 7],
    pub day: u8,
    pub every: u8,
    pub unit: IntervalUnit,
}

const FIELDS: [CronFault; 5] = [
    CronFault::Minute,
    CronFault::Hour,
    CronFault::Day,
    CronFault::Month,
    CronFault::Weekday,
];

fn parsed(cron: &str) -> Option<Cron> {
    Cron::from_str(cron).ok()
}

// Why: each field alone, the others open, tells which field is wrong, as
// the server's reading does; a cron that parses but matches no date (the
// 30th of February) never runs.
#[must_use]
pub fn cron_fault(cron: &str) -> Option<CronFault> {
    let parts: Vec<&str> = cron.split_whitespace().collect();
    if parts.len() != 5 {
        return Some(CronFault::Count);
    }
    for (index, fault) in FIELDS.iter().enumerate() {
        let alone: Vec<&str> = (0..5)
            .map(|other| if other == index { parts[other] } else { "*" })
            .collect();
        if parsed(&alone.join(" ")).is_none() {
            return Some(*fault);
        }
    }
    let Some(whole) = parsed(&parts.join(" ")) else {
        return Some(CronFault::Count);
    };
    let epoch = Utc.timestamp_opt(0, 0).single()?;
    whole
        .find_next_occurrence(&epoch, false)
        .err()
        .map(|_| CronFault::Never)
}

// Why: a cron firing at minute zero starts late when many schedules fire
// together; the form says so.
#[must_use]
pub fn on_the_hour(cron: &str) -> bool {
    cron_fault(cron).is_none() && cron.split_whitespace().next() == Some("0")
}

// Why: `HH:MM` as an hour and a minute, or nothing for a time that does not
// exist.
#[must_use]
pub fn clock(time: &str) -> Option<(u8, u8)> {
    let (hour, minute) = time.trim().split_once(':')?;
    let two = |s: &str| {
        (s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<u8>().ok())
            .flatten()
    };
    let (hour, minute) = (two(hour)?, two(minute)?);
    (hour < 24 && minute < 60).then_some((hour, minute))
}

// Why: The cron a preset or cadence writes, or nothing while it is incomplete.
#[must_use]
pub fn preset_cron(read: &PresetRead) -> Option<String> {
    if read.trigger == RoutineTrigger::Interval {
        return cadence_cron(read.every, read.unit);
    }
    let (hour, minute) = clock(&read.time)?;
    let at = format!("{minute} {hour}");
    match read.trigger {
        RoutineTrigger::Daily => Some(format!("{at} * * *")),
        RoutineTrigger::Weekdays => Some(format!("{at} * * 1-5")),
        RoutineTrigger::Weekly => {
            let days: Vec<String> = (0..7)
                .filter(|d| read.days[*d])
                .map(|d| d.to_string())
                .collect();
            (!days.is_empty()).then(|| format!("{at} * * {}", days.join(",")))
        },
        RoutineTrigger::Monthly => (1..=31)
            .contains(&read.day)
            .then(|| format!("{at} {} * *", read.day)),
        RoutineTrigger::Manual
        | RoutineTrigger::Interval
        | RoutineTrigger::Cron
        | RoutineTrigger::Once => None,
    }
}

#[must_use]
pub fn cadence_cron(every: u8, unit: IntervalUnit) -> Option<String> {
    match unit {
        IntervalUnit::Minutes if every == 1 => Some("* * * * *".to_owned()),
        IntervalUnit::Minutes if (2..=59).contains(&every) => Some(format!("*/{every} * * * *")),
        IntervalUnit::Hours if every == 1 => Some("0 * * * *".to_owned()),
        IntervalUnit::Hours if (2..=23).contains(&every) => Some(format!("0 */{every} * * *")),
        IntervalUnit::Minutes | IntervalUnit::Hours => None,
    }
}

fn step(field: &str, most: u8) -> Option<u8> {
    let n: u8 = field.strip_prefix("*/")?.parse().ok()?;
    (1..=most).contains(&n).then_some(n)
}

fn cadence_of(parts: &[&str]) -> Option<(u8, IntervalUnit)> {
    if parts.len() != 5 || parts[2..].iter().any(|f| *f != "*") {
        return None;
    }
    match (parts[0], parts[1]) {
        ("*", "*") => Some((1, IntervalUnit::Minutes)),
        ("0", "*") => Some((1, IntervalUnit::Hours)),
        (minute, "*") => step(minute, 59).map(|n| (n, IntervalUnit::Minutes)),
        ("0", hour) => step(hour, 23).map(|n| (n, IntervalUnit::Hours)),
        _ => None,
    }
}

fn number(field: &str, most: u8) -> Option<u8> {
    (field.len() <= 2 && field.bytes().all(|b| b.is_ascii_digit()))
        .then(|| field.parse::<u8>().ok())
        .flatten()
        .filter(|n| *n <= most)
}

fn weekdays(field: &str) -> Option<[bool; 7]> {
    let mut days = [false; 7];
    for day in field.split(',') {
        let n = (day.len() == 1).then(|| number(day, 7)).flatten()?;
        days[usize::from(n % 7)] = true;
    }
    Some(days)
}

// Why: A cron read as the shape that writes it; anything else is `Cron`, kept
// as written.
#[must_use]
pub fn preset_of(cron: &str, fallback: &PresetRead) -> PresetRead {
    let parts: Vec<&str> = cron.split_whitespace().collect();
    let custom = PresetRead {
        trigger: RoutineTrigger::Cron,
        ..fallback.clone()
    };
    if let Some((every, unit)) = cadence_of(&parts) {
        return PresetRead {
            trigger: RoutineTrigger::Interval,
            every,
            unit,
            ..fallback.clone()
        };
    }
    if parts.len() != 5 || parts[3] != "*" {
        return custom;
    }
    let (Some(minute), Some(hour)) = (number(parts[0], 59), number(parts[1], 23)) else {
        return custom;
    };
    let time = format!("{hour:02}:{minute:02}");
    let at = |trigger| PresetRead {
        trigger,
        time: time.clone(),
        ..fallback.clone()
    };
    match (parts[2], parts[4]) {
        ("*", "*") => at(RoutineTrigger::Daily),
        ("*", "1-5") => at(RoutineTrigger::Weekdays),
        ("*", week) => weekdays(week).map_or(custom, |days| PresetRead {
            days,
            ..at(RoutineTrigger::Weekly)
        }),
        (day, "*") => number(day, 31)
            .filter(|d| *d >= 1)
            .map_or(custom, |day| PresetRead {
                day,
                ..at(RoutineTrigger::Monthly)
            }),
        _ => custom,
    }
}

// Why: The next `count` runs of a cron after `now`, as wall times in `zone`;
// none for a cron or a zone that cannot be read.
#[must_use]
pub fn upcoming(
    cron: &str,
    zone_name: &str,
    now: DateTime<Utc>,
    count: usize,
) -> Vec<NaiveDateTime> {
    if cron_fault(cron).is_some() {
        return Vec::new();
    }
    let (Some(tz), Some(parsed)) = (zone(zone_name), parsed(cron)) else {
        return Vec::new();
    };
    parsed
        .iter_after(now.with_timezone(&tz))
        .take(count)
        .map(|at| at.naive_local())
        .collect()
}

static ZONES: OnceLock<Vec<&'static str>> = OnceLock::new();

// Why: every IANA zone chrono-tz knows, UTC with them, sorted once.
#[must_use]
pub fn zone_names() -> &'static [&'static str] {
    ZONES.get_or_init(|| {
        let mut names: Vec<&'static str> =
            chrono_tz::TZ_VARIANTS.iter().map(|tz| tz.name()).collect();
        names.sort_unstable();
        names
    })
}
