//! The locale layer's words in English.

use super::Words;

#[must_use]
pub const fn text(key: Words) -> &'static str {
    match key {
        Words::Now => "now",
        Words::MinuteOne => "{{count}} minute ago",
        Words::MinuteOther => "{{count}} minutes ago",
        Words::HourOne => "{{count}} hour ago",
        Words::HourOther => "{{count}} hours ago",
        Words::Yesterday => "yesterday",
        Words::Days => "{{count}} days ago",
        Words::LastWeek => "last week",
        Words::Weeks => "{{count}} weeks ago",
        Words::Date => "{{day}} {{month}} {{year}}",
        Words::FirstOfMonth => "1",
        Words::January => "January",
        Words::February => "February",
        Words::March => "March",
        Words::April => "April",
        Words::May => "May",
        Words::June => "June",
        Words::July => "July",
        Words::August => "August",
        Words::September => "September",
        Words::October => "October",
        Words::November => "November",
        Words::December => "December",
    }
}
