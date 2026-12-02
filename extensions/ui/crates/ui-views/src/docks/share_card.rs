//! The agent's share card, in the composer's place.
//!
//! When an agent asks to share a document, give it away or take access
//! back, this card stands where the composer was. It says
//! what would change, lets the person change the role asked for, and
//! offers Allow and Reject, with a reason field the reject can carry.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use crate::drive::share::strings::ShareWords as W;
use crate::drive::share::{ShareCard, ShareCardHost, ShareCardIntent, ShareCardKind, ShareLevel};

fn sentence(card: &ShareCard) -> (W, String) {
    let l = card.locale;
    let missing = W::CardMissing.text(l);
    let target = card.target.as_deref().unwrap_or(missing);
    let subject = card.subject.as_deref().unwrap_or(missing);
    let level = card.level.map_or(missing, |v| v.word(l));
    let args = [("target", target), ("subject", subject), ("level", level)];
    match card.kind {
        ShareCardKind::Grant => (W::CardGrantTitle, W::CardGrant.say(l, &args)),
        ShareCardKind::Transfer => (W::CardTransferTitle, W::CardTransfer.say(l, &args)),
        ShareCardKind::Revoke => (W::CardRevokeTitle, W::CardRevoke.say(l, &args)),
    }
}

fn press<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    busy: bool,
    (send, intent): (fn(&mut S, ShareCardIntent), ShareCardIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
}

#[must_use]
pub fn share_card<S: 'static>(
    t: &Tokens,
    card: &ShareCard,
    (size, host): (SizeClass, ShareCardHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = card.locale;
    let s = &t.layout.space;
    let (title, said) = sentence(card);
    let mut body = col()
        .key(format!("share-card-{}", card.call.as_str()))
        .role("group")
        .label(title.text(l))
        .w_full()
        .gap(s.xs)
        .child(typography::item_title(t, size, title.text(l)))
        .child(
            typography::body(t, size, said)
                .key("share-card-said")
                .wrap(),
        );
    if let Some(note) = &card.note {
        let note = W::CardNote.say(l, &[("note", note.as_str())]);
        body = body.child(
            typography::caption(t, size, note)
                .key("share-card-note")
                .wrap(),
        );
    }
    body = body.child(typography::caption(t, size, W::CardAsYou.text(l)).wrap());
    if card.ended {
        body = body.child(
            InlineNotice::new("share-card-ended", W::CardEnded.text(l))
                .size_class(size)
                .build(t),
        );
    }
    if let Some(error) = &card.error {
        body = body.child(
            InlineNotice::new("share-card-error", error.clone())
                .size_class(size)
                .build(t),
        );
    }
    if card.reasoning {
        return body.child(reason(t, card, host));
    }
    body.child(actions(t, card, host, layer))
}

fn actions<S: 'static>(
    t: &Tokens,
    card: &ShareCard,
    host: ShareCardHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = card.locale;
    let send = host.send;
    let call = card.call.clone();
    let mut line = row()
        .key("share-card-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .justify_end();
    if card.kind == ShareCardKind::Grant {
        line = line.child(roles(t, card, send, layer));
    }
    line = line.child(press(
        t,
        (
            "share-card-reason",
            W::CardSendDeny.text(l),
            ButtonKind::Ghost,
        ),
        card.busy,
        (send, ShareCardIntent::OpenReason(call.clone())),
    ));
    line = line.child(press(
        t,
        (
            "share-card-deny",
            W::CardDeny.text(l),
            ButtonKind::Secondary,
        ),
        card.busy,
        (send, ShareCardIntent::deny(call.clone())),
    ));
    if card.ended {
        return line.child(press(
            t,
            (
                "share-card-sign-in",
                W::CardSignIn.text(l),
                ButtonKind::Primary,
            ),
            card.busy,
            (send, ShareCardIntent::SignIn(call)),
        ));
    }
    line.child(press(
        t,
        (
            "share-card-approve",
            W::CardApprove.text(l),
            ButtonKind::Primary,
        ),
        card.busy,
        (send, ShareCardIntent::Approve(call)),
    ))
}

fn roles<S: 'static>(
    t: &Tokens,
    card: &ShareCard,
    send: fn(&mut S, ShareCardIntent),
    layer: &mut Vec<El>,
) -> El {
    let l = card.locale;
    let word = card
        .level
        .map_or_else(|| W::CardMissing.text(l), |v| v.word(l));
    let shown = W::CardRole.say(l, &[("level", word)]);
    let (open, close) = (card.call.clone(), card.call.clone());
    let trigger = ButtonProps::new("share-card-role", shown)
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .disabled(card.busy)
        .view(t, move |s: &mut S| {
            send(s, ShareCardIntent::OpenRoles(open.clone()));
        });
    let mut menu = Menu::new("share-card-roles", W::CardRoleMenu.text(l), trigger)
        .open(card.roles_open)
        .on_close(move |s: &mut S| send(s, ShareCardIntent::OpenRoles(close.clone())));
    for level in ShareLevel::GRANTED {
        let row = card.call.clone();
        menu = menu.item(
            MenuItem::new(format!("share-card-role-{}", level.key()), level.word(l))
                .checked(card.level == Some(level))
                .on_select(move |s: &mut S| {
                    send(
                        s,
                        ShareCardIntent::SetRole {
                            row: row.clone(),
                            level,
                        },
                    );
                }),
        );
    }
    menu.build(t, layer)
}

fn reason<S: 'static>(t: &Tokens, card: &ShareCard, host: ShareCardHost<S>) -> El {
    let l = card.locale;
    let (lens, send) = (host.reason, host.send);
    let field = TextFieldProps::new("share-card-reason-field", W::CardReason.text(l))
        .placeholder(W::CardReasonHint.text(l))
        .autofocus()
        .disabled(card.busy)
        .view(t, &card.reason, lens);
    let (cancel, deny) = (card.call.clone(), card.call.clone());
    let typed = card.reason.text.trim();
    let reason = (!typed.is_empty()).then(|| typed.to_owned());
    col()
        .key("share-card-reason-stage")
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .child(
            row()
                .w_full()
                .gap(t.layout.space.xs)
                .justify_end()
                .child(press(
                    t,
                    (
                        "share-card-reason-cancel",
                        W::Cancel.text(l),
                        ButtonKind::Ghost,
                    ),
                    card.busy,
                    (send, ShareCardIntent::CancelReason(cancel)),
                ))
                .child(press(
                    t,
                    (
                        "share-card-reason-send",
                        W::CardDeny.text(l),
                        ButtonKind::Danger,
                    ),
                    card.busy,
                    (send, ShareCardIntent::Deny { row: deny, reason }),
                )),
        )
}
