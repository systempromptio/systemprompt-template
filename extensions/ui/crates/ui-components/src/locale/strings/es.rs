//! The locale layer's words in Spanish.

use super::LocaleWords;

#[must_use]
pub(super) const fn text(key: LocaleWords) -> &'static str {
    match key {
        LocaleWords::Now => "ahora",
        LocaleWords::MinuteOne => "hace {{count}} minuto",
        LocaleWords::MinuteOther => "hace {{count}} minutos",
        LocaleWords::HourOne => "hace {{count}} hora",
        LocaleWords::HourOther => "hace {{count}} horas",
        LocaleWords::Yesterday => "ayer",
        LocaleWords::Days => "hace {{count}} días",
        LocaleWords::LastWeek => "la semana pasada",
        LocaleWords::Weeks => "hace {{count}} semanas",
        LocaleWords::ShortMinutes => "{{count}} min",
        LocaleWords::ShortHours => "{{count}} h",
        LocaleWords::ShortDays => "{{count}} d",
        LocaleWords::ShortWeeks => "{{count}} sem",
        LocaleWords::Date => "{{day}} de {{month}} de {{year}}",
        LocaleWords::FirstOfMonth => "1",
        LocaleWords::January => "enero",
        LocaleWords::February => "febrero",
        LocaleWords::March => "marzo",
        LocaleWords::April => "abril",
        LocaleWords::May => "mayo",
        LocaleWords::June => "junio",
        LocaleWords::July => "julio",
        LocaleWords::August => "agosto",
        LocaleWords::September => "septiembre",
        LocaleWords::October => "octubre",
        LocaleWords::November => "noviembre",
        LocaleWords::December => "diciembre",
    }
}
