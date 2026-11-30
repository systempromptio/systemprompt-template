//! Every picker intent on a key or in the command palette, in the table
//! shape the transcript's uses. The model picker's own key is the
//! composer's (`ComposerIntent::PickModel`) and the project switcher's the
//! frame's; the host opens the picker for both.

use super::{PickerIntent, PickerKind};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for PickerIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn picker_bindings() -> Vec<Binding<PickerIntent>> {
    vec![
        chord(PickerIntent::Open(PickerKind::Session), "Cmd+P"),
        chord(PickerIntent::Open(PickerKind::Agent), "Cmd+Shift+G"),
        chord(PickerIntent::Open(PickerKind::Mode), "Cmd+Shift+O"),
        chord(PickerIntent::Open(PickerKind::File), "@"),
        chord(PickerIntent::Open(PickerKind::Command), "/"),
        palette(PickerIntent::Open(PickerKind::Session), "Find a session"),
        palette(PickerIntent::Open(PickerKind::Model), "Switch model"),
        palette(PickerIntent::Open(PickerKind::Mode), "Change mode"),
        palette(PickerIntent::Open(PickerKind::Agent), "Change agent"),
        palette(PickerIntent::Open(PickerKind::Project), "Switch project"),
        palette(PickerIntent::Open(PickerKind::File), "Mention a file"),
        palette(
            PickerIntent::Open(PickerKind::Command),
            "Run a slash command",
        ),
        chord(PickerIntent::Choose, "Enter"),
        chord(PickerIntent::Close, "Escape"),
        palette(PickerIntent::Retry, "Load the list again"),
    ]
}
