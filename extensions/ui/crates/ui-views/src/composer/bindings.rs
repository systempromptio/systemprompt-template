//! Every composer intent on a key or in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ComposerIntent;
use super::strings::ComposerWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for ComposerIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn composer_bindings() -> Vec<Binding<ComposerIntent>> {
    composer_bindings_in(Locale::En)
}

#[must_use]
pub fn composer_bindings_in(locale: Locale) -> Vec<Binding<ComposerIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        chord(ComposerIntent::Send, "Enter"),
        chord(ComposerIntent::Stop, "Escape"),
        chord(ComposerIntent::EditLast, "Up"),
        chord(ComposerIntent::Attach, "Mod+U"),
        chord(ComposerIntent::RemoveAttachment, "Backspace"),
        chord(ComposerIntent::PickModel, "Mod+Shift+M"),
        palette(ComposerIntent::PickModel, say(W::PaletteModel)),
        palette(ComposerIntent::UseSuggestion, say(W::PaletteSuggestion)),
        palette(ComposerIntent::Dictate, say(W::PaletteDictate)),
        palette(ComposerIntent::Commands, say(W::PaletteCommands)),
        palette(ComposerIntent::Mentions, say(W::PaletteMentions)),
        palette(ComposerIntent::Command, say(W::PaletteCommand)),
        palette(ComposerIntent::Mention, say(W::PaletteMention)),
        palette(ComposerIntent::PasteImage, say(W::PalettePaste)),
        palette(ComposerIntent::PickEffort, say(W::PaletteEffort)),
        palette(ComposerIntent::Effort, say(W::PaletteEffortLevel)),
    ]
}
