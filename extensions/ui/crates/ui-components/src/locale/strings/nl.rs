//! The locale layer's words in Dutch.

use super::Words;

#[must_use]
pub const fn text(key: Words) -> &'static str {
    match key {
        Words::Now => "nu",
        Words::MinuteOne => "{{count}} minuut geleden",
        Words::MinuteOther => "{{count}} minuten geleden",
        Words::HourOne => "{{count}} uur geleden",
        Words::HourOther => "{{count}} uur geleden",
        Words::Yesterday => "gisteren",
        Words::Days => "{{count}} dagen geleden",
        Words::LastWeek => "vorige week",
        Words::Weeks => "{{count}} weken geleden",
        Words::Date => "{{day}} {{month}} {{year}}",
        Words::FirstOfMonth => "1",
        Words::January => "januari",
        Words::February => "februari",
        Words::March => "maart",
        Words::April => "april",
        Words::May => "mei",
        Words::June => "juni",
        Words::July => "juli",
        Words::August => "augustus",
        Words::September => "september",
        Words::October => "oktober",
        Words::November => "november",
        Words::December => "december",
    }
}
