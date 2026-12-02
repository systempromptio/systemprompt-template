//! The locale layer's words in Spanish.

use super::Words;

#[must_use]
pub const fn text(key: Words) -> &'static str {
    match key {
        Words::Now => "ahora",
        Words::MinuteOne => "hace {{count}} minuto",
        Words::MinuteOther => "hace {{count}} minutos",
        Words::HourOne => "hace {{count}} hora",
        Words::HourOther => "hace {{count}} horas",
        Words::Yesterday => "ayer",
        Words::Days => "hace {{count}} días",
        Words::LastWeek => "la semana pasada",
        Words::Weeks => "hace {{count}} semanas",
        Words::Date => "{{day}} de {{month}} de {{year}}",
        Words::FirstOfMonth => "1",
        Words::January => "enero",
        Words::February => "febrero",
        Words::March => "marzo",
        Words::April => "abril",
        Words::May => "mayo",
        Words::June => "junio",
        Words::July => "julio",
        Words::August => "agosto",
        Words::September => "septiembre",
        Words::October => "octubre",
        Words::November => "noviembre",
        Words::December => "diciembre",
    }
}
