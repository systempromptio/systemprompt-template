//! The locale layer's words in Dutch.

use super::LocaleWords;

#[must_use]
pub(super) const fn text(key: LocaleWords) -> &'static str {
    match key {
        LocaleWords::Now => "nu",
        LocaleWords::MinuteOne => "{{count}} minuut geleden",
        LocaleWords::MinuteOther => "{{count}} minuten geleden",
        LocaleWords::HourOne | LocaleWords::HourOther => "{{count}} uur geleden",
        LocaleWords::Yesterday => "gisteren",
        LocaleWords::Days => "{{count}} dagen geleden",
        LocaleWords::LastWeek => "vorige week",
        LocaleWords::Weeks => "{{count}} weken geleden",
        LocaleWords::ShortMinutes => "{{count}} min",
        LocaleWords::ShortHours => "{{count}} u",
        LocaleWords::ShortDays => "{{count}} d",
        LocaleWords::ShortWeeks => "{{count}} wk",
        LocaleWords::Date => "{{day}} {{month}} {{year}}",
        LocaleWords::FirstOfMonth => "1",
        LocaleWords::January => "januari",
        LocaleWords::February => "februari",
        LocaleWords::March => "maart",
        LocaleWords::April => "april",
        LocaleWords::May => "mei",
        LocaleWords::June => "juni",
        LocaleWords::July => "juli",
        LocaleWords::August => "augustus",
        LocaleWords::September => "september",
        LocaleWords::October => "oktober",
        LocaleWords::November => "november",
        LocaleWords::December => "december",
    }
}
