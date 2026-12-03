//! The language switch: the words in French.

use super::LanguageWords;

#[must_use]
pub(super) const fn text(key: LanguageWords) -> &'static str {
    match key {
        LanguageWords::Language => "Langue",
        LanguageWords::Missing => "{{language}}, pas encore rédigé",
        LanguageWords::Fallback => {
            "Il n'y a pas encore de version en {{asked}}. Vous lisez la version en {{shown}}."
        },
        LanguageWords::CreateFrom => {
            "Rédiger la version en {{asked}} à partir de celle en {{shown}}"
        },
        LanguageWords::Creating => "Création de la version en {{asked}}",
        LanguageWords::NoRights => "Votre accès permet de le lire, pas d'ajouter une langue",
        LanguageWords::CmdOpen => "Choisir la langue",
        LanguageWords::CmdClose => "Fermer la liste des langues",
        LanguageWords::CmdChoose => "Lire une autre langue",
        LanguageWords::CmdCreate => "Rédiger cette langue à partir d'une autre",
    }
}
