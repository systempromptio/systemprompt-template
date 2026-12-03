//! The locale layer's own words.
//!
//! Relative times, the long date and the
//! months, one table per language, and each language's name for itself. It is
//! also the worked example of the shape every view's strings module takes.

use super::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

crate::catalogue_keys! {
    /// The words relative times and dates are built from.
    pub enum LocaleWords {
        Now,
        MinuteOne,
        MinuteOther,
        HourOne,
        HourOther,
        Yesterday,
        Days,
        LastWeek,
        Weeks,
        ShortMinutes,
        ShortHours,
        ShortDays,
        ShortWeeks,
        Date,
        FirstOfMonth,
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
}

impl Catalogue for LocaleWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

// Why: a language picker names each language as its speakers write it, the
// same in every table.
#[must_use]
pub const fn endonym(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "English",
        Locale::Es => "Español",
        Locale::Fr => "Français",
        Locale::Nl => "Nederlands",
    }
}
