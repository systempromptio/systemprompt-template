//! The language switch: the words in English.

use super::LanguageWords;

#[must_use]
pub(super) const fn text(key: LanguageWords) -> &'static str {
    match key {
        LanguageWords::Language => "Language",
        LanguageWords::Missing => "{{language}}, not written yet",
        LanguageWords::Fallback => {
            "There is no {{asked}} version yet. You are reading the {{shown}} one."
        },
        LanguageWords::CreateFrom => "Write the {{asked}} version from the {{shown}} one",
        LanguageWords::Creating => "Creating the {{asked}} version",
        LanguageWords::NoRights => "Your access lets you read it, not add a language",
        LanguageWords::CmdOpen => "Choose the language",
        LanguageWords::CmdClose => "Close the language list",
        LanguageWords::CmdChoose => "Read another language",
        LanguageWords::CmdCreate => "Write this language from another",
    }
}
