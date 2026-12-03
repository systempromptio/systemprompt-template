//! The locale layer's words in English.

use super::LocaleWords;

#[must_use]
pub(super) const fn text(key: LocaleWords) -> &'static str {
    match key {
        LocaleWords::Now => "now",
        LocaleWords::MinuteOne => "{{count}} minute ago",
        LocaleWords::MinuteOther => "{{count}} minutes ago",
        LocaleWords::HourOne => "{{count}} hour ago",
        LocaleWords::HourOther => "{{count}} hours ago",
        LocaleWords::Yesterday => "yesterday",
        LocaleWords::Days => "{{count}} days ago",
        LocaleWords::LastWeek => "last week",
        LocaleWords::Weeks => "{{count}} weeks ago",
        LocaleWords::ShortMinutes => "{{count}} min",
        LocaleWords::ShortHours => "{{count}} h",
        LocaleWords::ShortDays => "{{count}} d",
        LocaleWords::ShortWeeks => "{{count}} wk",
        LocaleWords::Date => "{{day}} {{month}} {{year}}",
        LocaleWords::FirstOfMonth => "1",
        LocaleWords::January => "January",
        LocaleWords::February => "February",
        LocaleWords::March => "March",
        LocaleWords::April => "April",
        LocaleWords::May => "May",
        LocaleWords::June => "June",
        LocaleWords::July => "July",
        LocaleWords::August => "August",
        LocaleWords::September => "September",
        LocaleWords::October => "October",
        LocaleWords::November => "November",
        LocaleWords::December => "December",
    }
}
