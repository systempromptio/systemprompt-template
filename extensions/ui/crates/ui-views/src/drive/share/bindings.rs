//! Every share intent on a key or in the command palette. An intent on a row
//! takes the focused person, link or invitation.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::ShareIntent;
use super::strings::ShareWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for ShareIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn share_bindings(locale: Locale) -> Vec<Binding<ShareIntent>> {
    vec![
        chord(ShareIntent::Open, "Mod+Shift+S"),
        palette(ShareIntent::Open, W::CmdOpen.text(locale)),
        chord(ShareIntent::Close, "Escape"),
        palette(ShareIntent::Close, W::CmdClose.text(locale)),
        palette(ShareIntent::Invite, W::CmdInvite.text(locale)),
        palette(ShareIntent::InviteEmail, W::CmdInviteEmail.text(locale)),
        palette(ShareIntent::MailInvite, W::CmdMailInvite.text(locale)),
        palette(ShareIntent::CopyInvite, W::CmdCopyInvite.text(locale)),
        palette(ShareIntent::HideInvite, W::CmdHideInvite.text(locale)),
        palette(ShareIntent::OpenRoles, W::CmdRoles.text(locale)),
        palette(ShareIntent::set_role, W::CmdSetRole.text(locale)),
        palette(ShareIntent::Remove, W::CmdRemove.text(locale)),
        palette(ShareIntent::AskTransfer, W::CmdTransfer.text(locale)),
        palette(
            ShareIntent::ConfirmTransfer,
            W::CmdConfirmTransfer.text(locale),
        ),
        palette(
            ShareIntent::CancelTransfer,
            W::CmdCancelTransfer.text(locale),
        ),
        palette(ShareIntent::CreateLink, W::CmdCreateLink.text(locale)),
        palette(ShareIntent::CopyNewLink, W::CmdCopyNewLink.text(locale)),
        palette(ShareIntent::HideNewLink, W::CmdHideNewLink.text(locale)),
        palette(ShareIntent::AskRevokeLink, W::CmdAskRevokeLink.text(locale)),
        palette(ShareIntent::RevokeLink, W::CmdRevokeLink.text(locale)),
        palette(
            ShareIntent::AskRevokeInvite,
            W::CmdAskRevokeInvite.text(locale),
        ),
        palette(ShareIntent::RevokeInvite, W::CmdRevokeInvite.text(locale)),
        palette(ShareIntent::CancelRevoke, W::CmdCancelRevoke.text(locale)),
        palette(
            ShareIntent::CopyDocumentLink,
            W::CmdCopyDocument.text(locale),
        ),
        palette(ShareIntent::SignIn, W::CmdSignIn.text(locale)),
        palette(ShareIntent::OpenGovernance, W::CmdGovernance.text(locale)),
    ]
}
