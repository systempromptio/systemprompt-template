//! Every picker intent on a key or in the command palette, in the table
//! shape the transcript's uses. The model picker's own key is the
//! composer's (`ComposerIntent::PickModel`) and the project switcher's the
//! frame's; the host opens the picker for both.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::PickWords;
use super::{PickerIntent, PickerKind};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for PickerIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn picker_bindings() -> Vec<Binding<PickerIntent>> {
    picker_bindings_in(Locale::En)
}

#[must_use]
pub fn picker_bindings_in(l: Locale) -> Vec<Binding<PickerIntent>> {
    let w = |key: PickWords| key.text(l);
    vec![
        chord(PickerIntent::Open(PickerKind::Session), "Mod+P"),
        chord(PickerIntent::Open(PickerKind::Agent), "Mod+Shift+G"),
        chord(PickerIntent::Open(PickerKind::Mode), "Mod+Shift+O"),
        chord(PickerIntent::Open(PickerKind::File), "@"),
        chord(PickerIntent::Open(PickerKind::Command), "/"),
        palette(
            PickerIntent::Open(PickerKind::Session),
            w(PickWords::CmdSession),
        ),
        palette(
            PickerIntent::Open(PickerKind::Model),
            w(PickWords::CmdModel),
        ),
        palette(PickerIntent::Open(PickerKind::Mode), w(PickWords::CmdMode)),
        palette(
            PickerIntent::Open(PickerKind::Agent),
            w(PickWords::CmdAgent),
        ),
        palette(
            PickerIntent::Open(PickerKind::Project),
            w(PickWords::CmdProject),
        ),
        palette(PickerIntent::Open(PickerKind::File), w(PickWords::CmdFile)),
        palette(
            PickerIntent::Open(PickerKind::Command),
            w(PickWords::CmdCommand),
        ),
        chord(PickerIntent::Choose, "Enter"),
        chord(PickerIntent::Close, "Escape"),
        palette(PickerIntent::Retry, w(PickWords::CmdRetry)),
    ]
}
