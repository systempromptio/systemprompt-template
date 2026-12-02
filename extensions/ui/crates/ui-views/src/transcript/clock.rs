//! Times as a reader is told them: the absolute moment a relative time
//! ("6 min ago") stands for.

use systemprompt_ui_components::locale::{Catalogue, Locale, Month, date};

use super::strings::TranscriptWords as W;

// Why: the absolute time a relative one stands for, in UTC, so a reader of
// "6 min ago" can ask for the exact moment.
#[must_use]
pub(crate) fn absolute(locale: Locale, ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let minutes = ms.rem_euclid(86_400_000) / 60_000;
    // Why: days since 1970 to a civil date (the proleptic Gregorian
    // calendar), by eras of 400 years.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month0 = if mp < 10 { mp + 2 } else { mp - 10 };
    let year = yoe + era * 400 + i64::from(month0 <= 1);
    let year = year.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    let said = date(locale, year, Month::ALL[month0 as usize], day as u8);
    let time = format!("{:02}:{:02}", minutes / 60, minutes % 60);
    W::AtUtc.say(locale, &[("date", &said), ("time", &time)])
}
