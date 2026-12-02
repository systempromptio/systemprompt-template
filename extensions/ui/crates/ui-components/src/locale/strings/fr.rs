//! The locale layer's words in French.

use super::Words;

#[must_use]
pub const fn text(key: Words) -> &'static str {
    match key {
        Words::Now => "maintenant",
        Words::MinuteOne => "il y a {{count}} minute",
        Words::MinuteOther => "il y a {{count}} minutes",
        Words::HourOne => "il y a {{count}} heure",
        Words::HourOther => "il y a {{count}} heures",
        Words::Yesterday => "hier",
        Words::Days => "il y a {{count}} jours",
        Words::LastWeek => "la semaine dernière",
        Words::Weeks => "il y a {{count}} semaines",
        Words::Date => "{{day}} {{month}} {{year}}",
        Words::FirstOfMonth => "1er",
        Words::January => "janvier",
        Words::February => "février",
        Words::March => "mars",
        Words::April => "avril",
        Words::May => "mai",
        Words::June => "juin",
        Words::July => "juillet",
        Words::August => "août",
        Words::September => "septembre",
        Words::October => "octobre",
        Words::November => "novembre",
        Words::December => "décembre",
    }
}
