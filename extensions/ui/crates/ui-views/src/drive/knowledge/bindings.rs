//! Every knowledge intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::KnowledgeIntent;
use super::strings::KnowledgeWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for KnowledgeIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn knowledge_bindings_in(locale: Locale) -> Vec<Binding<KnowledgeIntent>> {
    vec![
        chord(KnowledgeIntent::Back, "Escape"),
        palette(KnowledgeIntent::Back, W::Back.text(locale)),
        palette(KnowledgeIntent::CloseNode, W::AllFolders.text(locale)),
        chord(KnowledgeIntent::Retry, "Mod+R"),
        palette(KnowledgeIntent::Retry, W::Retry.text(locale)),
        palette(KnowledgeIntent::OpenNode, W::CmdOpenNode.text(locale)),
        palette(KnowledgeIntent::ManageAccess, W::ManageAccess.text(locale)),
    ]
}
