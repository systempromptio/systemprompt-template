//! How long ago something happened and which day it was, said in the app's
//! language rather than the system's ("hace 2 minutos", not "2 minutes ago").

use systemprompt_screens::governance::Ago;

use super::catalogue::Catalogue;
use super::strings::Words;
use super::{Locale, Plural};

const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const MINUTES_PER_DAY: u64 = 1440;
const MINUTES_PER_WEEK: u64 = 10080;

/// A time past, rounded down to the largest whole unit it fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elapsed {
    Now,
    Minutes(u64),
    Hours(u64),
    Days(u64),
    Weeks(u64),
}

impl Elapsed {
    #[must_use]
    pub const fn from_seconds(seconds: u64) -> Self {
        let minutes = seconds / SECONDS_PER_MINUTE;
        if minutes == 0 {
            Self::Now
        } else if minutes < MINUTES_PER_HOUR {
            Self::Minutes(minutes)
        } else if minutes < MINUTES_PER_DAY {
            Self::Hours(minutes / MINUTES_PER_HOUR)
        } else if minutes < MINUTES_PER_WEEK {
            Self::Days(minutes / MINUTES_PER_DAY)
        } else {
            Self::Weeks(minutes / MINUTES_PER_WEEK)
        }
    }

    #[must_use]
    pub fn from_ago(ago: Ago) -> Self {
        match ago {
            Ago::JustNow => Self::Now,
            Ago::Minutes(n) => Self::Minutes(u64::from(n)),
            Ago::Hours(n) => Self::Hours(u64::from(n)),
            Ago::Days(n) => Self::Days(u64::from(n)),
        }
    }
}

#[must_use]
pub fn ago(locale: Locale, elapsed: Elapsed) -> String {
    let counted = |plural: Plural<Words>, n: u64| plural.say(locale, n, &[]);
    let fixed = |key: Words| key.text(locale).to_owned();
    match elapsed {
        Elapsed::Now
        | Elapsed::Minutes(0)
        | Elapsed::Hours(0)
        | Elapsed::Days(0)
        | Elapsed::Weeks(0) => fixed(Words::Now),
        Elapsed::Minutes(n) => counted(Plural::new(Words::MinuteOne, Words::MinuteOther), n),
        Elapsed::Hours(n) => counted(Plural::new(Words::HourOne, Words::HourOther), n),
        Elapsed::Days(1) => fixed(Words::Yesterday),
        Elapsed::Days(n) => Words::Days.say(locale, &[("count", n.to_string().as_str())]),
        Elapsed::Weeks(1) => fixed(Words::LastWeek),
        Elapsed::Weeks(n) => Words::Weeks.say(locale, &[("count", n.to_string().as_str())]),
    }
}

/// A month of the year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Month {
    January,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
}

impl Month {
    pub const ALL: [Self; 12] = [
        Self::January,
        Self::February,
        Self::March,
        Self::April,
        Self::May,
        Self::June,
        Self::July,
        Self::August,
        Self::September,
        Self::October,
        Self::November,
        Self::December,
    ];

    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL
            .into_iter()
            .nth(usize::from(number.checked_sub(1)?))
    }

    const fn word(self) -> Words {
        match self {
            Self::January => Words::January,
            Self::February => Words::February,
            Self::March => Words::March,
            Self::April => Words::April,
            Self::May => Words::May,
            Self::June => Words::June,
            Self::July => Words::July,
            Self::August => Words::August,
            Self::September => Words::September,
            Self::October => Words::October,
            Self::November => Words::November,
            Self::December => Words::December,
        }
    }
}

#[must_use]
pub fn date(locale: Locale, year: i32, month: Month, day: u8) -> String {
    let day = if day == 1 {
        Words::FirstOfMonth.text(locale).to_owned()
    } else {
        day.to_string()
    };
    Words::Date.say(
        locale,
        &[
            ("day", day.as_str()),
            ("month", month.word().text(locale)),
            ("year", year.to_string().as_str()),
        ],
    )
}
