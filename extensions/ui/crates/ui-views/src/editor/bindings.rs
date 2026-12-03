//! Every editor intent on a key or in the command palette, in the table
//! shape the transcript's uses. A mention takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::EditorIntent;
use super::model::{BlockStyle, InlineMark, Insertion};
use super::words::ChromeWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for EditorIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

const fn mark_keys(mark: InlineMark) -> &'static str {
    match mark {
        InlineMark::Bold => "Mod+B",
        InlineMark::Italic => "Mod+I",
        InlineMark::Underline => "Mod+U",
        InlineMark::Strike => "Mod+Shift+X",
        InlineMark::Code => "Mod+E",
    }
}

// Why: the one table of chords, read by the bindings and by the toolbar's
// tooltips so the two never disagree.
pub(super) const fn shortcut(intent: &EditorIntent) -> Option<&'static str> {
    Some(match intent {
        EditorIntent::Undo => "Mod+Z",
        EditorIntent::Redo => "Mod+Shift+Z",
        EditorIntent::ToggleMark(mark) => mark_keys(*mark),
        EditorIntent::EditLink => "Mod+K",
        EditorIntent::Indent => "Tab",
        EditorIntent::Outdent => "Shift+Tab",
        EditorIntent::Comment => "Mod+Alt+C",
        _ => return None,
    })
}

fn keyed(intent: EditorIntent) -> Binding<EditorIntent> {
    let keys = shortcut(&intent).unwrap_or_default();
    chord(intent, keys)
}

fn blocks(locale: Locale) -> Vec<Binding<EditorIntent>> {
    let mut out = Vec::new();
    for style in BlockStyle::ALL {
        out.push(palette(
            EditorIntent::SetStyle(style),
            style.word().text(locale),
        ));
    }
    for mark in InlineMark::ALL {
        out.push(keyed(EditorIntent::ToggleMark(mark)));
        out.push(palette(
            EditorIntent::ToggleMark(mark),
            mark.word().text(locale),
        ));
    }
    for insert in Insertion::ALL {
        out.push(palette(
            EditorIntent::Insert(insert),
            insert.word().text(locale),
        ));
    }
    out
}

#[must_use]
pub fn editor_bindings(locale: Locale) -> Vec<Binding<EditorIntent>> {
    let mut out = vec![
        keyed(EditorIntent::Undo),
        palette(EditorIntent::Undo, W::Undo.text(locale)),
        keyed(EditorIntent::Redo),
        palette(EditorIntent::Redo, W::Redo.text(locale)),
        palette(EditorIntent::ClearFormat, W::ClearFormat.text(locale)),
        keyed(EditorIntent::Indent),
        palette(EditorIntent::Indent, W::Indent.text(locale)),
        keyed(EditorIntent::Outdent),
        palette(EditorIntent::Outdent, W::Outdent.text(locale)),
        keyed(EditorIntent::EditLink),
        palette(EditorIntent::EditLink, W::Link.text(locale)),
        palette(EditorIntent::SaveLink, W::CmdSaveLink.text(locale)),
        palette(EditorIntent::RemoveLink, W::RemoveLink.text(locale)),
        keyed(EditorIntent::Comment),
        palette(EditorIntent::Comment, W::Comment.text(locale)),
        palette(EditorIntent::ToggleStyles, W::CmdStyles.text(locale)),
        palette(EditorIntent::ToggleMore, W::CmdMore.text(locale)),
        chord(EditorIntent::MenuUp, "ArrowUp"),
        palette(EditorIntent::MenuUp, W::CmdMenuUp.text(locale)),
        chord(EditorIntent::MenuDown, "ArrowDown"),
        palette(EditorIntent::MenuDown, W::CmdMenuDown.text(locale)),
        chord(EditorIntent::MenuPick, "Enter"),
        palette(EditorIntent::MenuPick, W::CmdMenuPick.text(locale)),
        chord(EditorIntent::MenuClose, "Escape"),
        palette(EditorIntent::MenuClose, W::CmdMenuClose.text(locale)),
        palette(EditorIntent::PickPerson, W::CmdPerson.text(locale)),
        palette(EditorIntent::AddRow, W::AddRow.text(locale)),
        palette(EditorIntent::RemoveRow, W::RemoveRow.text(locale)),
        palette(EditorIntent::AddColumn, W::AddColumn.text(locale)),
        palette(EditorIntent::RemoveColumn, W::RemoveColumn.text(locale)),
        palette(EditorIntent::ToggleHeaderRow, W::HeaderRow.text(locale)),
        chord(EditorIntent::ToggleSource, "Mod+Alt+U"),
        palette(EditorIntent::ToggleSource, W::CmdSource.text(locale)),
        palette(EditorIntent::Retry, W::CmdRetry.text(locale)),
    ];
    out.extend(blocks(locale));
    out
}
