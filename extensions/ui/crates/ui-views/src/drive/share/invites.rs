//! The invitations still pending: each email with its level and expiry, a
//! pending one revoked after a second press; an accepted one is a grant
//! now and is changed among the people with access.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::links::button;
use super::model::{PendingInvite, Revoking, SharePanel};
use super::strings::ShareWords as W;
use super::{ShareDispatch, ShareIntent};
use crate::transcript::RowRef;

pub(super) fn invites<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    size: SizeClass,
    send: ShareDispatch<S>,
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let mut section = col()
        .key("share-invites")
        .role("group")
        .label(W::InvitesTitle.text(l))
        .w_full()
        .gap(s.xs)
        .child(typography::item_title(t, size, W::InvitesTitle.text(l)));
    if panel.invites.is_empty() {
        return section
            .child(typography::caption(t, size, W::InvitesNone.text(l)).key("share-invites-none"));
    }
    let list = panel.invites.iter().fold(
        col()
            .key("share-invite-list")
            .role("list")
            .w_full()
            .gap(s.xs),
        |list, invite| list.child(line(t, panel, invite, size, send)),
    );
    section = section.child(list);
    section
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn line<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    invite: &PendingInvite,
    size: SizeClass,
    send: ShareDispatch<S>,
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let id = invite.id.as_str();
    let note = W::InvitesExpires.say(
        l,
        &[
            ("level", invite.level.word(l)),
            ("date", invite.expires.as_str()),
        ],
    );
    let (state, tone) = if invite.claimed {
        (W::InvitesClaimed, ChipTone::Success)
    } else {
        (W::InvitesPending, ChipTone::Neutral)
    };
    let mut line = row()
        .key(format!("share-invite-{id}"))
        .role("listitem")
        .label(invite.email.clone())
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(typography::body(t, size, invite.email.clone()))
                .child(typography::caption(t, size, note)),
        )
        .child(
            Chip::new(format!("share-invite-state-{id}"), state.text(l))
                .tone(tone)
                .build(t),
        );
    if invite.claimed || !panel.live() {
        return line;
    }
    let row_ref = RowRef(id.to_owned());
    if panel.revoking == Some(Revoking::Invite(invite.id.clone())) {
        line = line
            .child(button(
                t,
                (
                    format!("share-invite-keep-{id}"),
                    W::Cancel.text(l),
                    ButtonKind::Ghost,
                ),
                panel.busy,
                (send, ShareIntent::CancelRevoke),
            ))
            .child(button(
                t,
                (
                    format!("share-invite-confirm-{id}"),
                    W::InvitesConfirm.text(l),
                    ButtonKind::Danger,
                ),
                panel.busy,
                (send, ShareIntent::RevokeInvite(row_ref)),
            ));
        return line;
    }
    line.child(button(
        t,
        (
            format!("share-invite-revoke-{id}"),
            W::InvitesRevoke.text(l),
            ButtonKind::Ghost,
        ),
        panel.busy,
        (send, ShareIntent::AskRevokeInvite(row_ref)),
    ))
}
