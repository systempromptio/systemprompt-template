//! Times as a reader is told them: the absolute moment a relative time
//! ("6 min ago") stands for.

use chrono::{DateTime, Datelike, Timelike};
use systemprompt_ui_components::locale::{Catalogue, Locale, Month, date};

use super::strings::TranscriptWords as W;

// Why: the absolute time a relative one stands for, in UTC, so a reader of
// "6 min ago" can ask for the exact moment. A moment chrono cannot hold
// reads as the epoch rather than failing the row.
#[must_use]
pub(crate) fn absolute(locale: Locale, ms: i64) -> String {
    let at = DateTime::from_timestamp_millis(ms).unwrap_or_default();
    let month = usize::try_from(at.month0())
        .ok()
        .and_then(|m| Month::ALL.get(m).copied())
        .unwrap_or(Month::January);
    let day = u8::try_from(at.day()).unwrap_or(1);
    let said = date(locale, at.year(), month, day);
    let time = format!("{:02}:{:02}", at.hour(), at.minute());
    W::AtUtc.say(locale, &[("date", &said), ("time", &time)])
}
