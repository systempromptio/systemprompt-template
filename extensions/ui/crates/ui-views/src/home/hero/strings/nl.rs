//! The welcome's words in Dutch.

use super::HeroWords;

#[must_use]
pub(super) const fn text(key: HeroWords) -> &'static str {
    match key {
        HeroWords::Start => "Waar [beginnen] we?",
        HeroWords::Hello => "Hoi, [{{name}}]",
        HeroWords::Today => "Waar [werken] we vandaag aan?",
        HeroWords::Next => "Wat gaan we nu [maken]?",
        HeroWords::Hands => "Waar ben je [mee bezig]?",
        HeroWords::Help => "Waarmee kan ik je [helpen]?",
        HeroWords::Label => "Welkom",
        HeroWords::Compose => "Een bericht schrijven",
    }
}
