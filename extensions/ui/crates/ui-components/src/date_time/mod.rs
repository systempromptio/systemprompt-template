//! A date and time in a named zone: parsed, stepped a segment at a time,
//! held between a minimum and a maximum, and placed on the zone's clock
//! with the hour a DST change skips or repeats accounted for.

mod strings;
mod view;

pub use view::{DateTimeInput, DateTimeState};

use chrono::offset::LocalResult;
use chrono::{
    DateTime, Datelike, Months, NaiveDate, NaiveDateTime, TimeDelta, TimeZone, Timelike, Utc,
};
use chrono_tz::Tz;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

const FORMATS: [&str; 2] = ["%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M"];
// Why: no zone skips more than a day; the search for the first real
// minute after a gap stops there.
const GAP_SEARCH_MINUTES: i64 = 1440;

/// One part of the wall-clock value the keyboard edits on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DateSegment {
    Year,
    Month,
    Day,
    Hour,
    Minute,
}

impl DateSegment {
    pub const ALL: [Self; 5] = [Self::Year, Self::Month, Self::Day, Self::Hour, Self::Minute];

    #[must_use]
    pub const fn digits(self) -> usize {
        match self {
            Self::Year => 4,
            Self::Month | Self::Day | Self::Hour | Self::Minute => 2,
        }
    }

    #[must_use]
    pub fn value(self, wall: NaiveDateTime) -> u32 {
        match self {
            Self::Year => u32::try_from(wall.year()).unwrap_or_default(),
            Self::Month => wall.month(),
            Self::Day => wall.day(),
            Self::Hour => wall.hour(),
            Self::Minute => wall.minute(),
        }
    }
}

/// Where a wall-clock value lands on a zone's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    Exact(DateTime<Tz>),
    // Why: the hour the clocks go back holds the time twice; the earlier is
    // the one meant, as a calendar takes it.
    Repeated(DateTime<Tz>),
    // Why: the hour the clocks go forward never happens; the first real
    // minute after it is what the time becomes.
    Skipped(DateTime<Tz>),
}

impl Placed {
    #[must_use]
    pub const fn instant(self) -> DateTime<Tz> {
        match self {
            Self::Exact(at) | Self::Repeated(at) | Self::Skipped(at) => at,
        }
    }
}

/// Why a date-time cannot be kept as entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateProblem {
    UnknownZone,
    Skipped(DateTime<Tz>),
    BeforeMin(DateTime<Utc>),
    AfterMax(DateTime<Utc>),
}

#[must_use]
pub fn parse(text: &str) -> Option<NaiveDateTime> {
    let text = text.trim();
    FORMATS
        .iter()
        .find_map(|f| NaiveDateTime::parse_from_str(text, f).ok())
}

#[must_use]
pub fn format(wall: NaiveDateTime) -> String {
    wall.format(FORMATS[0]).to_string()
}

#[must_use]
pub fn zone(name: &str) -> Option<Tz> {
    name.parse().ok()
}

fn last_day(year: i32, month: u32) -> u32 {
    (28..=31)
        .rev()
        .find(|d| NaiveDate::from_ymd_opt(year, month, *d).is_some())
        .unwrap_or(28)
}

// Why: a year or month step keeps the day where the month allows it and
// takes the month's last day where it does not (31 January plus a month).
#[must_use]
pub fn step(wall: NaiveDateTime, segment: DateSegment, delta: i32) -> NaiveDateTime {
    let months = |n: i32| {
        let by = Months::new(n.unsigned_abs());
        if n >= 0 {
            wall.checked_add_months(by)
        } else {
            wall.checked_sub_months(by)
        }
    };
    let next = match segment {
        DateSegment::Year => months(delta.saturating_mul(12)),
        DateSegment::Month => months(delta),
        DateSegment::Day => wall.checked_add_signed(TimeDelta::days(i64::from(delta))),
        DateSegment::Hour => wall.checked_add_signed(TimeDelta::hours(i64::from(delta))),
        DateSegment::Minute => wall.checked_add_signed(TimeDelta::minutes(i64::from(delta))),
    };
    next.unwrap_or(wall)
}

// Why: a typed value for one segment; a day past the month's end becomes
// its last day, any other value out of range is refused.
#[must_use]
pub fn set(wall: NaiveDateTime, segment: DateSegment, value: u32) -> Option<NaiveDateTime> {
    let (year, month) = (wall.year(), wall.month());
    let date = |y: i32, m: u32| {
        let d = wall.day().min(last_day(y, m));
        NaiveDate::from_ymd_opt(y, m, d)
    };
    let next = match segment {
        DateSegment::Year => date(i32::try_from(value).ok()?, month)?.and_time(wall.time()),
        DateSegment::Month => date(year, value)?.and_time(wall.time()),
        DateSegment::Day => {
            let day = value.clamp(1, last_day(year, month));
            (value > 0).then_some(())?;
            wall.with_day(day)?
        },
        DateSegment::Hour => wall.with_hour(value)?,
        DateSegment::Minute => wall.with_minute(value)?,
    };
    Some(next)
}

#[must_use]
pub fn place(wall: NaiveDateTime, tz: Tz) -> Placed {
    match tz.from_local_datetime(&wall) {
        LocalResult::Single(at) => Placed::Exact(at),
        LocalResult::Ambiguous(earlier, _) => Placed::Repeated(earlier),
        LocalResult::None => {
            let first = (1..=GAP_SEARCH_MINUTES).find_map(|m| {
                let later = wall.checked_add_signed(TimeDelta::minutes(m))?;
                tz.from_local_datetime(&later).earliest()
            });
            Placed::Skipped(first.unwrap_or_else(|| tz.from_utc_datetime(&wall)))
        },
    }
}

// Why: the wall-clock value held between the bounds, which are instants
// so a bound means the same moment whatever zone is picked.
#[must_use]
pub fn clamp(
    wall: NaiveDateTime,
    tz: Tz,
    min: Option<DateTime<Utc>>,
    max: Option<DateTime<Utc>>,
) -> NaiveDateTime {
    let at = place(wall, tz).instant().with_timezone(&Utc);
    let bound = match (min, max) {
        (Some(min), _) if at < min => min,
        (_, Some(max)) if at > max => max,
        _ => return wall,
    };
    bound.with_timezone(&tz).naive_local()
}

pub fn check(
    wall: NaiveDateTime,
    zone_name: &str,
    min: Option<DateTime<Utc>>,
    max: Option<DateTime<Utc>>,
) -> Result<DateTime<Tz>, DateProblem> {
    let tz = zone(zone_name).ok_or(DateProblem::UnknownZone)?;
    let placed = place(wall, tz);
    if let Placed::Skipped(at) = placed {
        return Err(DateProblem::Skipped(at));
    }
    let at = placed.instant();
    match (min, max) {
        (Some(min), _) if at < min => Err(DateProblem::BeforeMin(min)),
        (_, Some(max)) if at > max => Err(DateProblem::AfterMax(max)),
        _ => Ok(at),
    }
}
