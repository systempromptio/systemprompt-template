//! The agent's share card as data: what the agent asks, the person's
//! answer in progress, and every intent the card can send.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::model::ShareLevel;
use super::strings::ShareWords as W;
use crate::transcript::{Binding, IntoMake, Make, RowRef, palette};

/// What the agent asks to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareCardKind {
    Grant,
    Transfer,
    Revoke,
}

/// One proposal waiting for the person, as the host read it from the call.
#[derive(Debug, Clone)]
pub struct ShareCard {
    pub call: RowRef,
    pub kind: ShareCardKind,
    pub target: Option<String>,
    pub subject: Option<String>,
    pub level: Option<ShareLevel>,
    pub note: Option<String>,
    pub ended: bool,
    pub roles_open: bool,
    pub reasoning: bool,
    pub reason: TextEdit,
    pub busy: bool,
    pub error: Option<String>,
    pub locale: Locale,
}

/// What a press on the share card asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShareCardIntent {
    Approve(RowRef),
    OpenRoles(RowRef),
    SetRole { row: RowRef, level: ShareLevel },
    OpenReason(RowRef),
    CancelReason(RowRef),
    Deny { row: RowRef, reason: Option<String> },
    SignIn(RowRef),
}

impl ShareCardIntent {
    // Why: a plain reject for the palette; the reason stage sends its text.
    #[must_use]
    pub const fn deny(row: RowRef) -> Self {
        Self::Deny { row, reason: None }
    }

    // Why: the palette's one role, the narrowest; the menu names each.
    #[must_use]
    pub const fn set_role(row: RowRef) -> Self {
        Self::SetRole {
            row,
            level: ShareLevel::View,
        }
    }
}

/// The host's lens onto the card's reason text, and its handler.
#[derive(Debug)]
pub struct ShareCardHost<S> {
    pub reason: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, ShareCardIntent),
}

impl<S> Clone for ShareCardHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ShareCardHost<S> {}

#[must_use]
#[expect(
    dead_code,
    reason = "no host draws the agent's share card yet; its keys join with it"
)]
fn share_card_bindings(locale: Locale) -> Vec<Binding<ShareCardIntent>> {
    vec![
        palette(ShareCardIntent::Approve, W::CmdCardApprove.text(locale)),
        palette(ShareCardIntent::OpenRoles, W::CmdCardRole.text(locale)),
        palette(ShareCardIntent::set_role, W::CmdSetRole.text(locale)),
        palette(ShareCardIntent::OpenReason, W::CmdCardReason.text(locale)),
        palette(ShareCardIntent::CancelReason, W::CmdCardCancel.text(locale)),
        palette(ShareCardIntent::deny, W::CmdCardDeny.text(locale)),
        palette(ShareCardIntent::SignIn, W::CmdCardSignIn.text(locale)),
    ]
}

impl IntoMake<Self> for ShareCardIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}
