//! Every Drive intent on a key or in the command palette, in the table shape
//! the transcript's uses. An intent on one entry takes the focused row.

use super::DriveIntent;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DriveIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn drive_bindings() -> Vec<Binding<DriveIntent>> {
    vec![
        chord(DriveIntent::Open, "Enter"),
        chord(DriveIntent::ToggleFolder, "Right"),
        palette(DriveIntent::OpenCrumb, "Go to this folder"),
        chord(DriveIntent::ClosePreview, "Escape"),
        chord(DriveIntent::CycleSort, "Cmd+Shift+S"),
        palette(DriveIntent::CycleSort, "Change the Drive's order"),
        chord(DriveIntent::Search, "Cmd+F"),
        palette(DriveIntent::ClearSearch, "Clear the Drive search"),
        palette(DriveIntent::LoadMore, "Load more documents"),
        chord(DriveIntent::RetryLoad, "Cmd+R"),
        palette(DriveIntent::RetryLoad, "Reload the Drive"),
        palette(DriveIntent::RetrySync, "Sync the Drive now"),
        palette(DriveIntent::Resolve, "Resolve this sync conflict"),
        chord(DriveIntent::OpenInBrowser, "Cmd+O"),
        palette(DriveIntent::AskForAccess, "Ask for access to the Drive"),
    ]
}
