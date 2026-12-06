//! The share panel's words in English.

use super::ShareWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Share => "Share",
        W::ShareTitle => "Share {{name}}",
        W::Invite => "Invite by name or email",
        W::InviteSend => "Invite",
        W::People => "People with access",
        W::Loading => "Loading who has access",
        W::You => "You",
        W::Owner => "Owner",
        W::LevelView => "View",
        W::LevelComment => "Comment",
        W::LevelEdit => "Edit",
        W::LevelShare => "Share",
        W::LevelOf => "Access of {{name}}",
        W::Remove => "Remove access",
        W::MakeOwner => "Make owner",
        W::FromFolder => "From the folder {{folder}}",
        W::ReasonYou => "What you change here is done as you.",
        W::ReasonSignIn => {
            "Sign in to act as you and change who has access here, or change it in Governance."
        },
        W::ReasonLevel => {
            "Your access ({{level}}) does not let you share this document: its owner can."
        },
        W::ReasonGovernance => {
            "Change who has access in Governance: only you can share this document."
        },
        W::SignIn => "Sign in",
        W::Governance => "Open in Governance",
        W::CopyLink => "Copy link",
        W::Cancel => "Cancel",
        W::LinksTitle => "Public link",
        W::LinksHint => "Anyone with a link can read this document without signing in.",
        W::LinksExpiry => "Link expires",
        W::ReasonRefused => "Sharing is not available from this session: {{reason}}",
        W::LinksRefused => "The link was not made: {{reason}}",
        W::LinksCreate => "Create link",
        W::LinksNew => "New public link",
        W::LinksOnce => "Copy it now: it will not be shown again.",
        W::LinksCopy => "Copy public link",
        W::LinksHide => "Done",
        W::LinksNone => "No active public links",
        W::LinksExpires => "Expires {{date}}",
        W::LinksNever => "Not opened yet",
        W::LinksOpens => "Opened {{count}} times, last {{when}}",
        W::LinksProtected => "Password",
        W::LinksRevoke => "Revoke",
        W::LinksConfirm => "Revoke link",
        W::InvitesTitle => "Invitations",
        W::InvitesNone => "No pending invitations",
        W::InvitesPending => "Pending",
        W::InvitesClaimed => "Accepted",
        W::InvitesExpires => "{{level}}, expires {{date}}",
        W::InvitesRevoke => "Revoke",
        W::InvitesConfirm => "Revoke invitation",
        W::TransferTitle => "Transfer {{name}}",
        W::TransferText => "{{person}} will own it. You keep edit access.",
        W::TransferConfirm => "Transfer to {{person}}",
        W::CmdOpen => "Share this document",
        W::CmdClose => "Close sharing",
        W::CmdInvite => "Invite the people named",
        W::CmdRoles => "Change this person's access",
        W::CmdSetRole => "Let this person only view",
        W::CmdRemove => "Remove this person's access",
        W::CmdTransfer => "Make this person the owner",
        W::CmdConfirmTransfer => "Transfer the ownership",
        W::CmdCancelTransfer => "Keep the ownership",
        W::CmdCreateLink => "Create a public link",
        W::CmdCopyNewLink => "Copy the new public link",
        W::CmdHideNewLink => "Hide the new public link",
        W::CmdAskRevokeLink => "Revoke this public link",
        W::CmdRevokeLink => "Confirm revoking the public link",
        W::CmdAskRevokeInvite => "Revoke this invitation",
        W::CmdRevokeInvite => "Confirm revoking the invitation",
        W::CmdCancelRevoke => "Keep it",
        W::CmdCopyDocument => "Copy the document's link",
        W::CmdSignIn => "Sign in to share as you",
        W::CmdGovernance => "Open sharing in Governance",
        W::OutsideOffer => {
            "{{email}} is not in the company yet: invite them to view, for {{days}} days."
        },
        W::OutsideSend => "Invite by email",
        W::InviteMade => "Invitation for {{email}}",
        W::InviteOnce => "Send it now: its link will not be shown again.",
        W::InviteMail => "Send by mail",
        W::InviteCopy => "Copy invitation link",
        W::InviteSubject => "{{name}}, shared with you",
        W::InviteBody => "Hello,\n\nI am sharing “{{name}}” with you:\n{{url}}\n",
        W::PersonUnavailable => {
            "This instance gives no session of your own here, so changes go as the app."
        },
        W::PersonEnded => "Your own session has ended: sign in as yourself to share.",
        W::PersonOn => "Signed in as yourself.",
        W::PersonRenewing => "Renewing your own session.",
        W::History => "Access history",
        W::RevokeAll => "Revoke all",
        W::OwnerWithheld => {
            "Access history and Revoke all are not available in this app yet: use Governance."
        },
        W::LinksRules => {
            "A link lasts up to 30 days. A password, if set, takes 8 characters or more."
        },
        W::RuleDays => "Pick an expiry from tomorrow to 30 days from now.",
        W::RulePassword => "The password needs 8 characters and at most 72 bytes.",
        W::CmdInviteEmail => "Invite the typed email from outside",
        W::CmdMailInvite => "Send the invitation by mail",
        W::CmdCopyInvite => "Copy the invitation link",
        W::CmdHideInvite => "Hide the new invitation",
    }
}
