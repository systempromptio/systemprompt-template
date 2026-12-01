//! Time in words. Lists show relative time; a detail and every accessibility
//! label show absolute time (X16). Both read the `now` the state carries,
//! never the wall clock, so a test that fixes it gets the same words.

use std::time::SystemTime;

use chrono::{DateTime, Utc};

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const WEEK: u64 = 7 * DAY;
// Why: under this many seconds a time reads as "just now" rather than as a
// count that would change under the reader's eyes.
const MOMENT: u64 = 45;

/// `at` relative to `now`: "just now", "5 min ago", "in 3 h", and the date
/// past a week.
#[must_use]
pub fn relative(now: DateTime<Utc>, at: DateTime<Utc>) -> String {
    let seconds = (now - at).num_seconds();
    let ahead = seconds < 0;
    let span = seconds.unsigned_abs();
    let words = if span < MOMENT {
        return if ahead { "in a moment" } else { "just now" }.to_owned();
    } else if span < HOUR {
        format!("{} min", (span + MINUTE / 2) / MINUTE)
    } else if span < DAY {
        format!("{} h", (span + HOUR / 2) / HOUR)
    } else if span < WEEK {
        format!("{} d", (span + DAY / 2) / DAY)
    } else {
        return at.format("%-d %b").to_string();
    };
    if ahead {
        format!("in {words}")
    } else {
        format!("{words} ago")
    }
}

/// `at` as a reader names it on a detail or hears it in a label.
#[must_use]
pub fn absolute(at: DateTime<Utc>) -> String {
    at.format("%-d %b %Y, %H:%M UTC").to_string()
}

#[must_use]
pub fn of_system(at: SystemTime) -> DateTime<Utc> {
    DateTime::<Utc>::from(at)
}

/// An instant the instance sent as RFC 3339 text, when it reads as one.
#[must_use]
pub fn parse(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

/// A cron expression in words: "Every day at 09:00 UTC", "Weekdays at
/// 09:00 UTC", "Every 15 minutes". Five fields, or six with seconds first
/// as core's scheduler reads them; a shape it has no words for reads as
/// the expression itself.
#[must_use]
pub fn cadence(cron: &str) -> String {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let rest = match fields.as_slice() {
        [_, rest @ ..] if rest.len() == 5 => rest,
        rest if rest.len() == 5 => rest,
        _ => return format!("On the schedule {cron}"),
    };
    let &[minute, hour, day, month, weekday] = rest else {
        return format!("On the schedule {cron}");
    };
    cadence_words(minute, hour, day, month, weekday)
        .unwrap_or_else(|| format!("On the schedule {cron}"))
}

fn number(field: &str) -> Option<u32> {
    field.parse().ok()
}

fn every(field: &str) -> Option<u32> {
    field.strip_prefix("*/").and_then(number)
}

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

fn cadence_words(
    minute: &str,
    hour: &str,
    day: &str,
    month: &str,
    weekday: &str,
) -> Option<String> {
    if month != "*" {
        return None;
    }
    let any_day = day == "*" && weekday == "*";
    if hour == "*" && any_day {
        if minute == "*" {
            return Some("Every minute".to_owned());
        }
        if let Some(n) = every(minute) {
            return Some(format!("Every {n} minutes"));
        }
        return match number(minute)? {
            0 => Some("Every hour".to_owned()),
            m => Some(format!("Every hour at {m:02} past")),
        };
    }
    if let Some(n) = every(hour)
        && any_day
        && number(minute) == Some(0)
    {
        return Some(format!("Every {n} hours"));
    }
    let at = format!("{:02}:{:02} UTC", number(hour)?, number(minute)?);
    match (day, weekday) {
        ("*", "*") => Some(format!("Every day at {at}")),
        ("*", "1-5" | "MON-FRI") => Some(format!("Weekdays at {at}")),
        ("*", "0,6" | "6,0" | "SAT,SUN") => Some(format!("Weekends at {at}")),
        ("*", single) => {
            let name = DAYS.get(usize::try_from(number(single)? % 7).ok()?)?;
            Some(format!("Every {name} at {at}"))
        },
        (date, "*") => Some(format!("Monthly on day {} at {at}", number(date)?)),
        _ => None,
    }
}

/// Whether two instants fall on the same minute: the poll redraws the
/// relative times only when the minute turns.
#[must_use]
pub fn same_minute(a: DateTime<Utc>, b: DateTime<Utc>) -> bool {
    a.timestamp().div_euclid(60) == b.timestamp().div_euclid(60)
}
