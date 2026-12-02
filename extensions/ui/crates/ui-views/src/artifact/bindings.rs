//! The working pane's artifact intents in the command palette, in the table
//! shape the transcript's uses.

use super::ArtifactIntent;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for ArtifactIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn artifact_bindings() -> Vec<Binding<ArtifactIntent>> {
    vec![
        palette(ArtifactIntent::Submit, "Submit the form"),
        palette(ArtifactIntent::CopyTable, "Copy the table"),
    ]
}
