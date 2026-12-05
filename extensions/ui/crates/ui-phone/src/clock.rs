//! Time in words.
//!
//! Lists show relative time; a detail and every accessibility label show
//! absolute time (X16). Both read the `now` the state carries, never the wall
//! clock, so a test that fixes it gets the same words.

use std::time::SystemTime;
use systemprompt_ui_components::locale::Elapsed;

use chrono::{DateTime, Datelike, Utc};

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const WEEK: u64 = 7 * DAY;
// Why: under this many seconds a time reads as "just now" rather than as a
// count that would change under the reader's eyes.
const MOMENT: u64 = 45;

// Why: `at` relative to `now`: "just now", "5 min ago", "in 3 h", and the date
// past a week, with its year when that is not this one, so a far span
// (a lapse in 2099, an epoch default) reads as a day and never as a count.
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
        let shape = if at.year() == now.year() {
            "%-d %b"
        } else {
            "%-d %b %Y"
        };
        return at.format(shape).to_string();
    };
    if ahead {
        format!("in {words}")
    } else {
        format!("{words} ago")
    }
}

// Why: `at` as a reader names it on a detail or hears it in a label.
#[must_use]
pub fn absolute(at: DateTime<Utc>) -> String {
    at.format("%-d %b %Y, %H:%M UTC").to_string()
}

#[must_use]
pub fn of_system(at: SystemTime) -> DateTime<Utc> {
    DateTime::<Utc>::from(at)
}

// Why: An instant the instance sent as RFC 3339 text, when it reads as one.
#[must_use]
pub fn parse(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

// Why: Whether two instants fall on the same minute: the poll redraws the
// relative times only when the minute turns.
#[must_use]
pub const fn same_minute(a: DateTime<Utc>, b: DateTime<Utc>) -> bool {
    a.timestamp().div_euclid(60) == b.timestamp().div_euclid(60)
}

// Why: how long ago `at` was, in the kit's whole units; an instant ahead of
// the clock reads as now.
#[must_use]
pub fn elapsed(now: DateTime<Utc>, at: DateTime<Utc>) -> Elapsed {
    Elapsed::from_seconds(u64::try_from((now - at).num_seconds()).unwrap_or(0))
}
