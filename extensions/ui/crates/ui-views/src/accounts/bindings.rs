//! Every instances intent on a key or in the command palette, in the table
//! shape the transcript's uses. An intent on one instance takes the focused
//! row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::AccountsIntent;
use super::words::AccountsWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for AccountsIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn accounts_bindings(l: Locale) -> Vec<Binding<AccountsIntent>> {
    vec![
        palette(AccountsIntent::OpenAdd, W::CmdAdd.text(l)),
        palette(AccountsIntent::CloseAdd, W::CmdCloseAdd.text(l)),
        palette(AccountsIntent::UrlEdited, W::CmdCheckUrl.text(l)),
        palette(AccountsIntent::Connect, W::CmdConnect.text(l)),
        chord(AccountsIntent::Activate, "Enter"),
        palette(AccountsIntent::Activate, W::CmdActivate.text(l)),
        palette(AccountsIntent::SignInAgain, W::CmdSignInAgain.text(l)),
        palette(AccountsIntent::CancelSignIn, W::CmdCancelSignIn.text(l)),
        palette(AccountsIntent::Recheck, W::CmdRecheck.text(l)),
        chord(AccountsIntent::StartRename, "F2"),
        palette(AccountsIntent::StartRename, W::CmdRename.text(l)),
        palette(AccountsIntent::SaveRename, W::CmdSaveRename.text(l)),
        chord(AccountsIntent::CancelRename, "Escape"),
        palette(AccountsIntent::CancelRename, W::CmdCancelRename.text(l)),
        palette(AccountsIntent::MoveUp, W::CmdMoveUp.text(l)),
        palette(AccountsIntent::MoveDown, W::CmdMoveDown.text(l)),
        palette(AccountsIntent::ToggleMenu, W::CmdMenu.text(l)),
        palette(AccountsIntent::CloseMenu, W::CmdCloseMenu.text(l)),
        chord(AccountsIntent::AskRemove, "Delete"),
        palette(AccountsIntent::AskRemove, W::CmdRemove.text(l)),
        palette(AccountsIntent::ConfirmRemove, W::CmdConfirmRemove.text(l)),
        palette(AccountsIntent::CancelRemove, W::CmdCancelRemove.text(l)),
        palette(AccountsIntent::Retry, W::CmdRetry.text(l)),
        palette(AccountsIntent::AskForAccess, W::CmdAsk.text(l)),
        palette(AccountsIntent::TogglePill, W::CmdPill.text(l)),
        palette(AccountsIntent::ClosePill, W::CmdClosePill.text(l)),
        palette(AccountsIntent::OpenInstances, W::CmdInstances.text(l)),
        palette(AccountsIntent::DismissNotice, W::CmdDismiss.text(l)),
        palette(AccountsIntent::RenewSession, W::CmdRenew.text(l)),
        palette(AccountsIntent::DismissExpiry, W::CmdNotNow.text(l)),
    ]
}
