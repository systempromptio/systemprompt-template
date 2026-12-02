//! The pane's questions: replace a value held under the same name, revoke
//! a credential, and the routine to grant one to.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::typography;

use super::draw::{button, kind_word};
use super::intent::{CredentialsHost, CredentialsIntent as I, credentials_dispatch as dispatch};
use super::model::{CredentialsAsk, CredentialsPane, HeldCredential};
use super::words::{CredentialsWords as W, one};

fn keep<S: CredentialsHost>(
    l: systemprompt_ui_components::locale::Locale,
    key: &str,
) -> DialogAction {
    DialogAction::new(key.to_owned(), W::Keep.text(l)).on_press(|s: &mut S| dispatch(s, I::Dismiss))
}

fn replace<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    held: &HeldCredential,
    layer: &mut Vec<El>,
) {
    let l = pane.locale;
    let title = W::ReplaceTitle.say(
        l,
        &[("name", &held.name), ("type", kind_word(l, held.kind))],
    );
    Dialog::new("credential-replace", title)
        .open(true)
        .description(W::ReplaceText.text(l))
        .on_close(|s: &mut S| dispatch(s, I::Dismiss))
        .action(keep::<S>(l, "credential-replace-keep"))
        .action(
            DialogAction::new("credential-replace-confirm", W::Replace.text(l))
                .kind(ActionKind::Primary)
                .on_press(|s: &mut S| dispatch(s, I::ConfirmReplace)),
        )
        .build(t, layer);
}

fn revoke<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    held: &HeldCredential,
    layer: &mut Vec<El>,
) {
    let l = pane.locale;
    Dialog::new(
        "credential-revoke",
        one(W::RevokeTitle, l, ("name", &held.name)),
    )
    .open(true)
    .description(W::RevokeText.text(l))
    .on_close(|s: &mut S| dispatch(s, I::Dismiss))
    .action(keep::<S>(l, "credential-revoke-keep"))
    .action(
        DialogAction::new("credential-revoke-confirm", W::Revoke.text(l))
            .kind(ActionKind::Danger)
            .on_press(|s: &mut S| dispatch(s, I::ConfirmRevoke)),
    )
    .build(t, layer);
}

fn grant<S: CredentialsHost>(
    t: &Tokens,
    pane: &CredentialsPane,
    held: &HeldCredential,
    layer: &mut Vec<El>,
) {
    let l = pane.locale;
    let mut dialog = Dialog::new(
        "credential-grant",
        one(W::GrantTitle, l, ("name", &held.name)),
    )
    .open(true)
    .close_label(W::Close.text(l))
    .on_close(|s: &mut S| dispatch(s, I::Dismiss));
    if pane.routines.is_empty() {
        dialog = dialog.child(
            typography::caption(t, SizeClass::Regular, W::GrantNone.text(l))
                .key("credential-grant-none"),
        );
    }
    for routine in &pane.routines {
        let target = routine.id.clone();
        dialog = dialog.child(button(
            t,
            (
                format!("credential-grant-to-{}", routine.id.as_str()),
                &routine.name,
                ButtonKind::Secondary,
            ),
            (false, false, SizeClass::Regular),
            move |s: &mut S| dispatch(s, I::GrantTo(target.clone())),
        ));
    }
    dialog.build(t, layer);
}

pub(super) fn dialogs<S: CredentialsHost>(t: &Tokens, pane: &CredentialsPane, layer: &mut Vec<El>) {
    let Some(ask) = &pane.ask else {
        return;
    };
    let id = match ask {
        CredentialsAsk::Replace(id) | CredentialsAsk::Revoke(id) | CredentialsAsk::Grant(id) => id,
    };
    let Some(held) = pane.find(id) else {
        return;
    };
    match ask {
        CredentialsAsk::Replace(_) => replace::<S>(t, pane, held, layer),
        CredentialsAsk::Revoke(_) => revoke::<S>(t, pane, held, layer),
        CredentialsAsk::Grant(_) => grant::<S>(t, pane, held, layer),
    }
}
