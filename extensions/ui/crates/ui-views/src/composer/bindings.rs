//! Every composer intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use super::ComposerIntent;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for ComposerIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn composer_bindings() -> Vec<Binding<ComposerIntent>> {
    vec![
        chord(ComposerIntent::Send, "Enter"),
        chord(ComposerIntent::Stop, "Escape"),
        chord(ComposerIntent::EditLast, "Up"),
        chord(ComposerIntent::Attach, "Mod+U"),
        chord(ComposerIntent::RemoveAttachment, "Backspace"),
        chord(ComposerIntent::PickModel, "Mod+Shift+M"),
        palette(ComposerIntent::PickModel, "Change model"),
        palette(ComposerIntent::UseSuggestion, "Use the focused suggestion"),
        palette(ComposerIntent::Dictate, "Start or stop dictation"),
        palette(ComposerIntent::Commands, "Run a command"),
        palette(ComposerIntent::Mentions, "Mention a file"),
        palette(ComposerIntent::Command, "Run the focused command"),
        palette(ComposerIntent::Mention, "Mention the focused file"),
        palette(ComposerIntent::PasteImage, "Attach the copied image"),
    ]
}
