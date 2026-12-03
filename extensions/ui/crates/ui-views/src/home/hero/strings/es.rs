//! The welcome's words in Spanish.

use super::HeroWords;

#[must_use]
pub(super) const fn text(key: HeroWords) -> &'static str {
    match key {
        HeroWords::Start => "¿Por dónde [empezamos]?",
        HeroWords::Hello => "Hola, [{{name}}]",
        HeroWords::Today => "¿En qué [trabajamos] hoy?",
        HeroWords::Next => "¿Qué [preparamos] ahora?",
        HeroWords::Hands => "¿Qué tienes [entre manos]?",
        HeroWords::Help => "¿En qué te echo [una mano]?",
        HeroWords::Label => "Bienvenida",
        HeroWords::Compose => "Escribir un mensaje",
    }
}
