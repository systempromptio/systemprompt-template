//! The paired phones as a card of list rows: name, platform, presence and
//! last seen for each, with rename in a kit field and revoke, hairlines
//! between rows; revoke all as the card's action; and the empty list.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{Empty, divided};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::words::RemoteWords as W;
use super::{PairedPhone, RemoteHost, RemoteIntent as I, RemotePageModel, RemotePlatform};
use crate::governance::touch_height;

fn small<S: 'static>(
    t: &Tokens,
    (key, label): (String, &str),
    kind: ButtonKind,
    (send, intent): (fn(&mut S, I), I),
    size: SizeClass,
) -> El {
    ButtonProps::new(key, label)
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn subtitle(l: Locale, phone: &PairedPhone) -> String {
    let platform = match phone.platform {
        RemotePlatform::Ios => W::Ios,
        RemotePlatform::Android => W::Android,
        RemotePlatform::Other => W::OtherPlatform,
    };
    let seen = phone.last_seen.as_ref().map_or_else(
        || W::NeverSeen.text(l).to_owned(),
        |when| W::LastSeen.say(l, &[("time", when.as_str())]),
    );
    let paired = W::Paired.say(l, &[("time", phone.paired.as_str())]);
    format!("{} · {seen} · {paired}", platform.text(l))
}

fn renaming<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    phone: &PairedPhone,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let error = model
        .rename_empty
        .then(|| W::RenameEmpty.text(l).to_owned());
    let field = TextFieldProps::new(
        "remote-rename",
        W::RenameField.say(l, &[("name", phone.name.as_str())]),
    )
    .labelless()
    .autofocus()
    .error(error)
    .view(t, host.name, host.edit);
    row()
        .key(format!("remote-phone-{}", phone.id.as_str()))
        .w_full()
        .gap(t.layout.space.sm)
        .items_center()
        .child(col().w_full().child(field))
        .child(small(
            t,
            ("remote-rename-save".to_owned(), W::RenameSave.text(l)),
            ButtonKind::Primary,
            (send, I::SaveRename),
            size,
        ))
        .child(small(
            t,
            ("remote-rename-cancel".to_owned(), W::Cancel.text(l)),
            ButtonKind::Ghost,
            (send, I::CancelRename),
            size,
        ))
}

fn phone_row<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    phone: &PairedPhone,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    if model.renaming.as_ref() == Some(&phone.id) {
        return renaming(t, model, phone, host, size);
    }
    let l = model.locale;
    let send = host.send;
    let id = phone.id.as_str();
    let (tone, said) = if phone.online {
        (Tone::Success, W::Online)
    } else {
        (Tone::Neutral, W::OfflineDevice)
    };
    let actions = row()
        .gap(t.layout.space.xs)
        .child(small(
            t,
            (format!("remote-rename-{id}"), W::Rename.text(l)),
            ButtonKind::Ghost,
            (send, I::Rename(phone.id.clone())),
            size,
        ))
        .child(small(
            t,
            (format!("remote-revoke-{id}"), W::Revoke.text(l)),
            ButtonKind::Danger,
            (send, I::Revoke(phone.id.clone())),
            size,
        ));
    ListRow::new(format!("remote-phone-{id}"), phone.name.clone())
        .subtitle(subtitle(l, phone))
        .leading(StatusDot::new(format!("remote-presence-{id}"), tone, said.text(l)).build(t))
        .meta(said.text(l))
        .trailing(actions)
        .size_class(size)
        .build(t)
}

pub(super) fn section<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let card = Card::new("remote-phones").title(W::DevicesTitle.text(l), None);
    if model.phones.is_empty() {
        return card
            .child(
                Empty::new(
                    "remote-phones-empty",
                    W::DevicesEmptyTitle.text(l),
                    W::DevicesEmpty.text(l),
                )
                .glyph(&systemprompt_ui_components::glyphs::PHONE)
                .build(t, size),
            )
            .build(t);
    }
    let rows = model
        .phones
        .iter()
        .map(|p| phone_row(t, model, p, host, size))
        .collect();
    let card = card.child(col().key("remote-phones-rows").w_full().children(divided(
        t,
        "remote-phones",
        rows,
    )));
    let card = if model.phones.len() > 1 {
        card.action(small(
            t,
            ("remote-revoke-all".to_owned(), W::RevokeAll.text(l)),
            ButtonKind::Danger,
            (host.send, I::RevokeAll),
            size,
        ))
    } else {
        card
    };
    card.build(t)
}
