//! The welcome's words in French.

use super::HeroWords;

#[must_use]
pub(super) const fn text(key: HeroWords) -> &'static str {
    match key {
        HeroWords::Start => "Par où [commençons]-nous ?",
        HeroWords::Hello => "Bonjour, [{{name}}]",
        HeroWords::Today => "Sur quoi [travaillons]-nous aujourd’hui ?",
        HeroWords::Next => "Que [préparons]-nous maintenant ?",
        HeroWords::Hands => "Qu’avez-vous [en cours] ?",
        HeroWords::Help => "Comment puis-je vous [aider] ?",
        HeroWords::Label => "Bienvenue",
        HeroWords::Compose => "Écrire un message",
    }
}
