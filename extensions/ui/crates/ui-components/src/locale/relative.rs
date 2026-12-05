//! How long ago something happened and which day it was, said in the app's
//! language rather than the system's ("hace 2 minutos", not "2 minutes ago").

use systemprompt_models::session::time::Ago;

use super::catalogue::Catalogue;
use super::strings::LocaleWords;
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
    let counted = |plural: Plural<LocaleWords>, n: u64| plural.say(locale, n, &[]);
    let fixed = |key: LocaleWords| key.text(locale).to_owned();
    match elapsed {
        Elapsed::Now
        | Elapsed::Minutes(0)
        | Elapsed::Hours(0)
        | Elapsed::Days(0)
        | Elapsed::Weeks(0) => fixed(LocaleWords::Now),
        Elapsed::Minutes(n) => counted(
            Plural::new(LocaleWords::MinuteOne, LocaleWords::MinuteOther),
            n,
        ),
        Elapsed::Hours(n) => counted(Plural::new(LocaleWords::HourOne, LocaleWords::HourOther), n),
        Elapsed::Days(1) => fixed(LocaleWords::Yesterday),
        Elapsed::Days(n) => LocaleWords::Days.say(locale, &[("count", n.to_string().as_str())]),
        Elapsed::Weeks(1) => fixed(LocaleWords::LastWeek),
        Elapsed::Weeks(n) => LocaleWords::Weeks.say(locale, &[("count", n.to_string().as_str())]),
    }
}

// Why: the same time as [`ago`] in the few characters a Compact row's
// trailing column has; the row's spoken label keeps the long form.
#[must_use]
pub fn ago_short(locale: Locale, elapsed: Elapsed) -> String {
    let counted = |key: LocaleWords, n: u64| key.say(locale, &[("count", n.to_string().as_str())]);
    match elapsed {
        Elapsed::Now
        | Elapsed::Minutes(0)
        | Elapsed::Hours(0)
        | Elapsed::Days(0)
        | Elapsed::Weeks(0) => LocaleWords::Now.text(locale).to_owned(),
        Elapsed::Minutes(n) => counted(LocaleWords::ShortMinutes, n),
        Elapsed::Hours(n) => counted(LocaleWords::ShortHours, n),
        Elapsed::Days(n) => counted(LocaleWords::ShortDays, n),
        Elapsed::Weeks(n) => counted(LocaleWords::ShortWeeks, n),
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

    const fn word(self) -> LocaleWords {
        match self {
            Self::January => LocaleWords::January,
            Self::February => LocaleWords::February,
            Self::March => LocaleWords::March,
            Self::April => LocaleWords::April,
            Self::May => LocaleWords::May,
            Self::June => LocaleWords::June,
            Self::July => LocaleWords::July,
            Self::August => LocaleWords::August,
            Self::September => LocaleWords::September,
            Self::October => LocaleWords::October,
            Self::November => LocaleWords::November,
            Self::December => LocaleWords::December,
        }
    }
}

#[must_use]
pub fn date(locale: Locale, year: i32, month: Month, day: u8) -> String {
    let day = if day == 1 {
        LocaleWords::FirstOfMonth.text(locale).to_owned()
    } else {
        day.to_string()
    };
    LocaleWords::Date.say(
        locale,
        &[
            ("day", day.as_str()),
            ("month", month.word().text(locale)),
            ("year", year.to_string().as_str()),
        ],
    )
}
