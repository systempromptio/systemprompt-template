//! Every Drive intent on a key or in the command palette, in the table shape
//! the transcript's uses. An intent on one entry takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use systemprompt_ui_components::reference::Reference;

use super::DriveIntent;
use super::strings::DrivePageWords as W;
use crate::transcript::{Binding, IntoMake, Make, RowRef, chord, palette};

impl IntoMake<Self> for DriveIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl DriveIntent {
    #[must_use]
    pub fn open_reference(row: RowRef) -> Self {
        let RowRef(text) = row;
        Self::OpenReference(Reference::from_row(&text))
    }
}

#[must_use]
pub fn drive_bindings() -> Vec<Binding<DriveIntent>> {
    drive_bindings_in(Locale::En)
}

// Why: the palette names each command in the app's language; the key table
// is the same in every one.
#[must_use]
pub fn drive_bindings_in(locale: Locale) -> Vec<Binding<DriveIntent>> {
    vec![
        chord(DriveIntent::Open, "Enter"),
        chord(DriveIntent::ToggleFolder, "Right"),
        palette(DriveIntent::OpenCrumb, W::CmdOpenCrumb.text(locale)),
        chord(DriveIntent::ClosePreview, "Escape"),
        chord(DriveIntent::CycleSort, "Mod+Alt+S"),
        palette(DriveIntent::CycleSort, W::CmdSort.text(locale)),
        chord(DriveIntent::Search, "Mod+F"),
        palette(DriveIntent::ClearSearch, W::CmdClearSearch.text(locale)),
        palette(DriveIntent::LoadMore, W::LoadMore.text(locale)),
        chord(DriveIntent::RetryLoad, "Mod+R"),
        palette(DriveIntent::RetryLoad, W::CmdReload.text(locale)),
        palette(DriveIntent::RetrySync, W::CmdSyncNow.text(locale)),
        palette(DriveIntent::ToggleSyncIssues, W::CmdShowIssues.text(locale)),
        palette(DriveIntent::Resolve, W::CmdResolve.text(locale)),
        chord(DriveIntent::OpenInBrowser, "Mod+Alt+O"),
        palette(DriveIntent::SignInAsYourself, W::CmdReview.text(locale)),
        palette(DriveIntent::AcceptProposal, W::CmdAccept.text(locale)),
        palette(DriveIntent::RejectProposal, W::CmdReject.text(locale)),
        palette(DriveIntent::AskForAccess, W::CmdAsk.text(locale)),
        palette(
            DriveIntent::ChooseSyncFolder,
            W::CmdChooseFolder.text(locale),
        ),
        palette(DriveIntent::StopSync, W::CmdStopSync.text(locale)),
        chord(DriveIntent::ReplyTo, "Mod+Alt+R"),
        palette(DriveIntent::ReplyTo, W::CmdReplyTo.text(locale)),
        chord(DriveIntent::SendReply, "Mod+Enter"),
        palette(DriveIntent::SendReply, W::CmdSendReply.text(locale)),
        palette(DriveIntent::CancelReply, W::CmdDiscardReply.text(locale)),
        palette(DriveIntent::ResolveThread, W::CmdResolveThread.text(locale)),
        palette(
            DriveIntent::open_reference,
            W::CmdOpenReference.text(locale),
        ),
    ]
}
