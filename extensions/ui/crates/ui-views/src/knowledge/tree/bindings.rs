//! Every tree intent on a key or in the command palette, in the table shape
//! the transcript's uses. An intent on one row takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::DocTreeIntent;
use crate::knowledge::strings::KnowledgeWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DocTreeIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn doc_tree_bindings(locale: Locale) -> Vec<Binding<DocTreeIntent>> {
    vec![
        chord(DocTreeIntent::Open, "Enter"),
        palette(DocTreeIntent::Open, W::CmdOpen.text(locale)),
        palette(DocTreeIntent::Focus, W::CmdFocus.text(locale)),
        chord(DocTreeIntent::Expand, "Right"),
        palette(DocTreeIntent::Expand, W::CmdExpand.text(locale)),
        chord(DocTreeIntent::Collapse, "Left"),
        palette(DocTreeIntent::Collapse, W::CmdCollapse.text(locale)),
        chord(DocTreeIntent::FocusNext, "Down"),
        palette(DocTreeIntent::FocusNext, W::CmdNextRow.text(locale)),
        chord(DocTreeIntent::FocusPrevious, "Up"),
        palette(DocTreeIntent::FocusPrevious, W::CmdPreviousRow.text(locale)),
        chord(DocTreeIntent::FocusFirst, "Home"),
        palette(DocTreeIntent::FocusFirst, W::CmdFirstRow.text(locale)),
        chord(DocTreeIntent::FocusLast, "End"),
        palette(DocTreeIntent::FocusLast, W::CmdLastRow.text(locale)),
        chord(DocTreeIntent::NewDocument, "Mod+Alt+N"),
        palette(DocTreeIntent::NewDocument, W::CmdNewDocument.text(locale)),
        chord(DocTreeIntent::NewFolder, "Mod+Alt+Shift+N"),
        palette(DocTreeIntent::NewFolder, W::CmdNewFolder.text(locale)),
        chord(DocTreeIntent::Rename, "F2"),
        palette(DocTreeIntent::Rename, W::CmdRename.text(locale)),
        chord(DocTreeIntent::SaveRename, "Mod+Enter"),
        palette(DocTreeIntent::SaveRename, W::CmdSaveRename.text(locale)),
        chord(DocTreeIntent::CancelRename, "Escape"),
        palette(DocTreeIntent::CancelRename, W::CmdCancelRename.text(locale)),
        chord(DocTreeIntent::Trash, "Delete"),
        palette(DocTreeIntent::Trash, W::CmdTrash.text(locale)),
        palette(DocTreeIntent::Restore, W::CmdRestore.text(locale)),
        palette(DocTreeIntent::ToggleTrash, W::CmdToggleTrash.text(locale)),
        palette(DocTreeIntent::Retry, W::CmdRetryTree.text(locale)),
        palette(
            DocTreeIntent::RetryChildren,
            W::CmdRetryChildren.text(locale),
        ),
    ]
}
