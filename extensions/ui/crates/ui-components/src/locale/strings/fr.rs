//! The locale layer's words in French.

use super::LocaleWords;

#[must_use]
pub(super) const fn text(key: LocaleWords) -> &'static str {
    match key {
        LocaleWords::Now => "maintenant",
        LocaleWords::MinuteOne => "il y a {{count}} minute",
        LocaleWords::MinuteOther => "il y a {{count}} minutes",
        LocaleWords::HourOne => "il y a {{count}} heure",
        LocaleWords::HourOther => "il y a {{count}} heures",
        LocaleWords::Yesterday => "hier",
        LocaleWords::Days => "il y a {{count}} jours",
        LocaleWords::LastWeek => "la semaine dernière",
        LocaleWords::Weeks => "il y a {{count}} semaines",
        LocaleWords::ShortMinutes => "{{count}} min",
        LocaleWords::ShortHours => "{{count}} h",
        LocaleWords::ShortDays => "{{count}} j",
        LocaleWords::ShortWeeks => "{{count}} sem",
        LocaleWords::Date => "{{day}} {{month}} {{year}}",
        LocaleWords::FirstOfMonth => "1er",
        LocaleWords::January => "janvier",
        LocaleWords::February => "février",
        LocaleWords::March => "mars",
        LocaleWords::April => "avril",
        LocaleWords::May => "mai",
        LocaleWords::June => "juin",
        LocaleWords::July => "juillet",
        LocaleWords::August => "août",
        LocaleWords::September => "septembre",
        LocaleWords::October => "octobre",
        LocaleWords::November => "novembre",
        LocaleWords::December => "décembre",
    }
}
