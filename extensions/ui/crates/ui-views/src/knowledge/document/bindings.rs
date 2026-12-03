//! Every document intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::KnowledgeDocumentIntent;
use super::words::DocumentWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for KnowledgeDocumentIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn knowledge_document_bindings(locale: Locale) -> Vec<Binding<KnowledgeDocumentIntent>> {
    let say = |w: W| w.text(locale);
    vec![
        palette(KnowledgeDocumentIntent::OpenCrumb, say(W::CmdCrumb)),
        chord(KnowledgeDocumentIntent::ToggleProperties, "Mod+Alt+P"),
        palette(
            KnowledgeDocumentIntent::ToggleProperties,
            say(W::CmdProperties),
        ),
        palette(KnowledgeDocumentIntent::ToggleFlag, say(W::CmdFlag)),
        palette(KnowledgeDocumentIntent::OpenChoice, say(W::CmdOpenChoice)),
        palette(KnowledgeDocumentIntent::CloseChoice, say(W::CmdCloseChoice)),
        palette(KnowledgeDocumentIntent::Choose, say(W::CmdChoose)),
        palette(KnowledgeDocumentIntent::ToggleTag, say(W::CmdTag)),
        palette(KnowledgeDocumentIntent::OpenFile, say(W::CmdFile)),
        chord(KnowledgeDocumentIntent::Save, "Mod+S"),
        palette(KnowledgeDocumentIntent::Save, say(W::CmdSave)),
        chord(KnowledgeDocumentIntent::Discard, "Escape"),
        palette(KnowledgeDocumentIntent::Discard, say(W::CmdDiscard)),
        palette(
            KnowledgeDocumentIntent::ConfirmDiscard,
            say(W::CmdConfirmDiscard),
        ),
        palette(KnowledgeDocumentIntent::KeepEditing, say(W::CmdKeepEditing)),
        palette(KnowledgeDocumentIntent::KeepMine, say(W::CmdKeepMine)),
        palette(KnowledgeDocumentIntent::TakeTheirs, say(W::CmdTakeTheirs)),
        chord(KnowledgeDocumentIntent::Retry, "Mod+R"),
        palette(KnowledgeDocumentIntent::Retry, say(W::CmdRetry)),
    ]
}
