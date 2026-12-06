//! Every remote control intent in the command palette, in the table shape
//! the transcript's uses. An intent on one phone or session takes the
//! focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::RemoteIntent;
use super::words::RemoteWords as W;
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for RemoteIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn remote_bindings_in(locale: Locale) -> Vec<Binding<RemoteIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(RemoteIntent::Toggle, say(W::CmdToggle)),
        palette(RemoteIntent::ConfirmEnable, say(W::CmdConfirm)),
        palette(RemoteIntent::CancelEnable, say(W::CmdCancel)),
        palette(RemoteIntent::Retry, say(W::CmdRetry)),
        palette(RemoteIntent::Pair, say(W::Pair)),
        palette(RemoteIntent::RefreshPairing, say(W::CmdRefresh)),
        palette(RemoteIntent::ClosePairing, say(W::CmdClosePairing)),
        palette(RemoteIntent::CopyCode, say(W::CmdCopy)),
        palette(RemoteIntent::rename, say(W::CmdRename)),
        palette(RemoteIntent::SaveRename, say(W::CmdSaveRename)),
        palette(RemoteIntent::CancelRename, say(W::CmdCancelRename)),
        palette(RemoteIntent::revoke, say(W::CmdRevoke)),
        palette(RemoteIntent::RevokeAll, say(W::CmdRevokeAll)),
        palette(RemoteIntent::ConfirmRevoke, say(W::CmdConfirmRevoke)),
        palette(RemoteIntent::CancelRevoke, say(W::CmdCancelRevoke)),
        palette(RemoteIntent::AcknowledgeKey, say(W::CmdAcknowledge)),
        palette(RemoteIntent::open_shared, say(W::CmdOpenShared)),
        palette(RemoteIntent::stop_sharing, say(W::CmdStopSharing)),
        palette(RemoteIntent::ShowMoreLog, say(W::CmdShowMoreLog)),
    ]
}
