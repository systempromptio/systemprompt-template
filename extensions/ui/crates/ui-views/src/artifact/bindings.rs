//! The working pane's artifact intents in the command palette, in the table
//! shape the transcript's uses.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ArtifactIntent;
use super::strings::ArtifactWords as W;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for ArtifactIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn artifact_bindings() -> Vec<Binding<ArtifactIntent>> {
    bindings(Locale::En)
}

// Why: the palette names each command in the app's language.
fn bindings(locale: Locale) -> Vec<Binding<ArtifactIntent>> {
    vec![
        palette(ArtifactIntent::Submit, W::CmdSubmit.text(locale)),
        palette(ArtifactIntent::CopyTable, W::CmdCopyTable.text(locale)),
    ]
}
