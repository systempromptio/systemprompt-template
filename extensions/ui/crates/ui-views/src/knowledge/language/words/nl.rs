//! The language switch: the words in Dutch.

use super::LanguageWords;

#[must_use]
pub(super) const fn text(key: LanguageWords) -> &'static str {
    match key {
        LanguageWords::Language => "Taal",
        LanguageWords::Missing => "{{language}}, nog niet geschreven",
        LanguageWords::Fallback => {
            "Er is nog geen versie in het {{asked}}. Je leest de versie in het {{shown}}."
        },
        LanguageWords::CreateFrom => {
            "De versie in het {{asked}} schrijven vanuit die in het {{shown}}"
        },
        LanguageWords::Creating => "De versie in het {{asked}} wordt gemaakt",
        LanguageWords::NoRights => "Met je toegang kun je het lezen, geen taal toevoegen",
        LanguageWords::CmdOpen => "De taal kiezen",
        LanguageWords::CmdClose => "De talenlijst sluiten",
        LanguageWords::CmdChoose => "Een andere taal lezen",
        LanguageWords::CmdCreate => "Deze taal vanuit een andere schrijven",
    }
}
