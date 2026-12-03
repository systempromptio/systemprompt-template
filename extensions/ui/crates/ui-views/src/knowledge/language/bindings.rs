//! Every language intent on a key or in the command palette.
//!
//! `Choose` and `CreateFrom` take the language code as the row they act on.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::KnowledgeLanguageIntent;
use super::words::LanguageWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for KnowledgeLanguageIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn knowledge_language_bindings(locale: Locale) -> Vec<Binding<KnowledgeLanguageIntent>> {
    vec![
        chord(KnowledgeLanguageIntent::OpenMenu, "Mod+Alt+L"),
        palette(KnowledgeLanguageIntent::OpenMenu, W::CmdOpen.text(locale)),
        chord(KnowledgeLanguageIntent::CloseMenu, "Escape"),
        palette(KnowledgeLanguageIntent::CloseMenu, W::CmdClose.text(locale)),
        palette(KnowledgeLanguageIntent::Choose, W::CmdChoose.text(locale)),
        palette(
            KnowledgeLanguageIntent::CreateFrom,
            W::CmdCreate.text(locale),
        ),
    ]
}
