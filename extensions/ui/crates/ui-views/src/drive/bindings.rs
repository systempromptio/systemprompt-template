//! Every Drive intent on a key or in the command palette, in the table shape
//! the transcript's uses. An intent on one entry takes the focused row.

use super::DriveIntent;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DriveIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

const REVIEW: &str = "Review the proposed changes in the browser";
const CHOOSE_FOLDER: &str = "Choose the Drive's sync folder";

#[must_use]
pub fn drive_bindings() -> Vec<Binding<DriveIntent>> {
    vec![
        chord(DriveIntent::Open, "Enter"),
        chord(DriveIntent::ToggleFolder, "Right"),
        palette(DriveIntent::OpenCrumb, "Go to this folder"),
        chord(DriveIntent::ClosePreview, "Escape"),
        chord(DriveIntent::CycleSort, "Mod+Alt+S"),
        palette(DriveIntent::CycleSort, "Change the Drive's order"),
        chord(DriveIntent::Search, "Mod+F"),
        palette(DriveIntent::ClearSearch, "Clear the Drive search"),
        palette(DriveIntent::LoadMore, "Load more documents"),
        chord(DriveIntent::RetryLoad, "Mod+R"),
        palette(DriveIntent::RetryLoad, "Reload the Drive"),
        palette(DriveIntent::RetrySync, "Sync the Drive now"),
        palette(DriveIntent::ToggleSyncIssues, "Show the sync problems"),
        palette(DriveIntent::Resolve, "Resolve this sync conflict"),
        chord(DriveIntent::OpenInBrowser, "Mod+Alt+O"),
        palette(DriveIntent::ReviewInBrowser, REVIEW),
        palette(DriveIntent::AskForAccess, "Ask for access to the Drive"),
        palette(DriveIntent::ChooseSyncFolder, CHOOSE_FOLDER),
        palette(DriveIntent::StopSync, "Stop syncing the Drive"),
        chord(DriveIntent::ReplyTo, "Mod+Alt+R"),
        palette(DriveIntent::ReplyTo, "Reply to this thread"),
        chord(DriveIntent::SendReply, "Mod+Enter"),
        palette(DriveIntent::SendReply, "Send the reply"),
        palette(DriveIntent::CancelReply, "Discard the reply"),
        palette(DriveIntent::ResolveThread, "Resolve this thread"),
    ]
}
