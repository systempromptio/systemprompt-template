//! The panel's reach outside the company and the person's own standing: an
//! address the instance does not know offered as an invitation, the
//! invitation just made with Send by mail and Copy, how the person's own
//! session stands, and the owner's access history and Revoke all, which
//! this host cannot serve and draws shut with the reason.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::links::button;
use super::model::{MadeInvite, PersonState, SharePanel};
use super::people::NO_KEYS;
use super::rules::{INVITE_DAYS, outside_email};
use super::strings::ShareWords as W;
use super::{ShareDispatch, ShareFields, ShareIntent};

pub(super) fn offer<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    fields: ShareFields<'_>,
    (size, send): (SizeClass, ShareDispatch<S>),
) -> Option<El> {
    if !panel.live() {
        return None;
    }
    let email = outside_email(fields.invite)?;
    let l = panel.locale;
    let days = INVITE_DAYS.to_string();
    let note = W::OutsideOffer.say(l, &[("email", email.as_str()), ("days", days.as_str())]);
    Some(
        row()
            .key("share-outside")
            .role("group")
            .label(note.clone())
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .min_w(t.layout.space.none)
                    .child(typography::caption(t, size, note).wrap()),
            )
            .child(button(
                t,
                (
                    "share-outside-send".to_owned(),
                    W::OutsideSend.text(l),
                    ButtonKind::Primary,
                ),
                panel.busy,
                (send, ShareIntent::InviteEmail),
            )),
    )
}

pub(super) fn made<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    made: &MadeInvite,
    (size, send): (SizeClass, ShareDispatch<S>),
) -> El {
    let l = panel.locale;
    let s = &t.layout.space;
    let actions = [
        (
            "share-invite-mail",
            W::InviteMail,
            ButtonKind::Primary,
            ShareIntent::MailInvite,
        ),
        (
            "share-invite-copy",
            W::InviteCopy,
            ButtonKind::Secondary,
            ShareIntent::CopyInvite,
        ),
        (
            "share-invite-hide",
            W::LinksHide,
            ButtonKind::Ghost,
            ShareIntent::HideInvite,
        ),
    ];
    let buttons = actions
        .into_iter()
        .fold(row().gap(s.xs), |r, (key, word, kind, intent)| {
            r.child(button(
                t,
                (key.to_owned(), word.text(l), kind),
                false,
                (send, intent),
            ))
        });
    col()
        .key("share-invite-made")
        .role("group")
        .label(W::InviteMade.say(l, &[("email", made.email.as_str())]))
        .w_full()
        .gap(s.xxs)
        .child(typography::body(
            t,
            size,
            W::InviteMade.say(l, &[("email", made.email.as_str())]),
        ))
        .child(typography::caption(t, size, W::InviteOnce.text(l)).wrap())
        .child(buttons)
}

pub(super) fn person(t: &Tokens, panel: &SharePanel, size: SizeClass) -> El {
    let word = match panel.person {
        PersonState::Unavailable => W::PersonUnavailable,
        PersonState::Ended => W::PersonEnded,
        PersonState::On => W::PersonOn,
        PersonState::Renewing => W::PersonRenewing,
    };
    typography::caption(t, size, word.text(panel.locale))
        .key("share-person-state")
        .wrap()
}

fn shut<S: 'static>(
    t: &Tokens,
    panel: &SharePanel,
    (key, word, kind): (&str, W, ButtonKind),
) -> El {
    ButtonProps::new(key, word.text(panel.locale).to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(true)
        .tooltip(W::OwnerWithheld.text(panel.locale), NO_KEYS)
        .view(t, |_: &mut S| {})
}

pub(super) fn withheld<S: 'static>(t: &Tokens, panel: &SharePanel, size: SizeClass) -> El {
    let s = &t.layout.space;
    let mut tools = row().gap(s.xs).child(shut::<S>(
        t,
        panel,
        ("share-history", W::History, ButtonKind::Ghost),
    ));
    if panel.mine {
        tools = tools.child(shut::<S>(
            t,
            panel,
            ("share-revoke-all", W::RevokeAll, ButtonKind::Danger),
        ));
    }
    col()
        .key("share-owner-tools")
        .role("group")
        .label(W::History.text(panel.locale))
        .w_full()
        .gap(s.xxs)
        .child(tools)
        .child(
            typography::caption(t, size, W::OwnerWithheld.text(panel.locale))
                .key("share-owner-withheld")
                .wrap(),
        )
}
