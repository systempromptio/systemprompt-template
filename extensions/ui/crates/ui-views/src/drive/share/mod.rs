//! The share panel of a Drive document.
//!
//! The people with access and their levels, an invite through the kit's
//! mention field, the invitations still pending, the public links with
//! their expiry, and the ownership transfer behind the kit's sheet dialog.
//! The host owns a [`SharePanel`] and lends the view a [`ShareHost`]; a
//! press never changes the panel here, it hands the host a [`ShareIntent`].

mod bindings;
mod invites;
mod links;
pub mod mail;
mod model;
mod outside;
mod panel;
mod people;
pub mod rules;
pub(crate) mod strings;
mod transfer;

pub use bindings::share_bindings;
pub use model::{
    Grantee, LinkOpens, MadeInvite, OwnerTransfer, PendingInvite, PersonState, PublicLinkLine,
    Revoking, ShareLevel, ShareOffer, SharePanel,
};
pub use panel::{SHARE_KEY, share_panel, share_popover_anchored};
pub use transfer::transfer_dialog;

use systemprompt_ui_components::date_time::DateTimeState;
use systemprompt_ui_components::mention_field::MentionState;
use systemprompt_ui_components::zone_picker::ZoneState;

use crate::transcript::RowRef;

/// What a press or a key in the share panel asks the host to do. A row is
/// the person, link or invitation it names, by its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShareIntent {
    Open,
    Close,
    Invite,
    InviteEmail,
    MailInvite,
    CopyInvite,
    HideInvite,
    OpenRoles(RowRef),
    SetRole { row: RowRef, level: ShareLevel },
    Remove(RowRef),
    AskTransfer(RowRef),
    ConfirmTransfer,
    CancelTransfer,
    CreateLink,
    CopyNewLink,
    HideNewLink,
    AskRevokeLink(RowRef),
    RevokeLink(RowRef),
    AskRevokeInvite(RowRef),
    RevokeInvite(RowRef),
    CancelRevoke,
    CopyDocumentLink,
    SignIn,
    OpenGovernance,
}

impl ShareIntent {
    // Why: the palette's one level change, the narrowest; the row's menu
    // names every level.
    #[must_use]
    pub const fn set_role(row: RowRef) -> Self {
        Self::SetRole {
            row,
            level: ShareLevel::View,
        }
    }
}

/// How a share view hands an intent to the host's state.
pub type ShareDispatch<S> = fn(&mut S, ShareIntent);

/// The host's lenses onto the fields the panel edits, and its handler.
#[derive(Debug)]
pub struct ShareHost<S> {
    pub invite: fn(&mut S) -> &mut MentionState,
    pub expiry: fn(&mut S) -> &mut DateTimeState,
    pub zone: fn(&mut S) -> &mut ZoneState,
    pub choose_zone: fn(&mut S, &str),
    pub send: ShareDispatch<S>,
}

impl<S> Clone for ShareHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ShareHost<S> {}

/// What the panel draws from beside the panel itself: the people the
/// mention field offers, the expiry field's value and the zones it lists.
#[derive(Debug, Clone, Copy)]
pub struct ShareFields<'a> {
    pub invite: &'a MentionState,
    pub found: &'a [systemprompt_ui_components::mention_field::Person],
    pub expiry: &'a DateTimeState,
    pub zones: &'a [&'a str],
}
