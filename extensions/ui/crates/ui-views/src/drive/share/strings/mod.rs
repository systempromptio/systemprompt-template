//! Every word the share panel and the agent's share card show, one table
//! per language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum ShareWords {
        Share,
        ShareTitle,
        Invite,
        InviteSend,
        People,
        Loading,
        You,
        Owner,
        LevelView,
        LevelComment,
        LevelEdit,
        LevelShare,
        LevelOf,
        Remove,
        MakeOwner,
        FromFolder,
        ReasonYou,
        ReasonSignIn,
        ReasonLevel,
        ReasonGovernance,
        ReasonRefused,
        LinksRefused,
        SignIn,
        Governance,
        CopyLink,
        Cancel,
        LinksTitle,
        LinksHint,
        LinksExpiry,
        LinksCreate,
        LinksNew,
        LinksOnce,
        LinksCopy,
        LinksHide,
        LinksNone,
        LinksExpires,
        LinksNever,
        LinksOpens,
        LinksProtected,
        LinksRevoke,
        LinksConfirm,
        InvitesTitle,
        InvitesNone,
        InvitesPending,
        InvitesClaimed,
        InvitesExpires,
        InvitesRevoke,
        InvitesConfirm,
        TransferTitle,
        TransferText,
        TransferConfirm,
        CmdOpen,
        CmdClose,
        CmdInvite,
        CmdRoles,
        CmdSetRole,
        CmdRemove,
        CmdTransfer,
        CmdConfirmTransfer,
        CmdCancelTransfer,
        CmdCreateLink,
        CmdCopyNewLink,
        CmdHideNewLink,
        CmdAskRevokeLink,
        CmdRevokeLink,
        CmdAskRevokeInvite,
        CmdRevokeInvite,
        CmdCancelRevoke,
        CmdCopyDocument,
        CmdSignIn,
        CmdGovernance,
        OutsideOffer,
        OutsideSend,
        InviteMade,
        InviteOnce,
        InviteMail,
        InviteCopy,
        InviteSubject,
        InviteBody,
        PersonUnavailable,
        PersonEnded,
        PersonOn,
        PersonRenewing,
        History,
        RevokeAll,
        OwnerWithheld,
        LinksRules,
        RuleDays,
        RulePassword,
        CmdInviteEmail,
        CmdMailInvite,
        CmdCopyInvite,
        CmdHideInvite,
    }
}

impl Catalogue for ShareWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ShareWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ShareWords>();
    }
}
