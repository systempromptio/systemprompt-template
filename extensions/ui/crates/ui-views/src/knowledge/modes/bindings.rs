//! Every mode intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::KnowledgeModesIntent;
use super::words::ModesWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for KnowledgeModesIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn knowledge_modes_bindings(locale: Locale) -> Vec<Binding<KnowledgeModesIntent>> {
    vec![
        chord(KnowledgeModesIntent::Read, "Mod+Alt+1"),
        palette(KnowledgeModesIntent::Read, W::CmdRead.text(locale)),
        chord(KnowledgeModesIntent::Edit, "Mod+Alt+2"),
        palette(KnowledgeModesIntent::Edit, W::CmdEdit.text(locale)),
        chord(KnowledgeModesIntent::Source, "Mod+Alt+3"),
        palette(KnowledgeModesIntent::Source, W::CmdSource.text(locale)),
    ]
}
