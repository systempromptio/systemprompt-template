//! The remote control page: its header, the load states, the switch with
//! what it means, the relay's state, and the sections below it; the
//! turn-on question and the revoke question go on the layer.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::{Spinner, StatusDot};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{
    RelayState, RemoteHost, RemoteIntent as I, RemoteLoad, RemoteNotOffered, RemotePageModel,
    RevokeAsk, devices, live, pairing, security,
};
use crate::governance::touch_height;

pub const REMOTE_PAGE_KEY: &str = "remote-page";

fn header(t: &Tokens, model: &RemotePageModel, size: SizeClass) -> El {
    let l = model.locale;
    col()
        .key("remote-header")
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::page_title(t, size, W::Title.text(l)).key("remote-title"))
        .child(
            typography::body(t, size, W::Description.text(l))
                .key("remote-description")
                .wrap(),
        )
}

fn load<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> Option<El> {
    let l = model.locale;
    let send = host.send;
    Some(match &model.load {
        RemoteLoad::Ready => return None,
        RemoteLoad::Loading => Spinner::default()
            .label(W::Loading.text(l))
            .build(t)
            .key("remote-loading"),
        RemoteLoad::Offline => InlineNotice::new("remote-offline", W::Offline.text(l))
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Polite),
        RemoteLoad::Failed { reason } => InlineNotice::new(
            "remote-failed",
            W::Unavailable.say(l, &[("reason", reason.as_str())]),
        )
        .size_class(size)
        .action(W::Retry.text(l), move |s: &mut S| send(s, I::Retry))
        .build(t)
        .live_region(LiveRegion::Assertive),
    })
}

fn relay_words(model: &RemotePageModel) -> (String, Tone) {
    let l = model.locale;
    let at = [("instance", model.instance.as_str())];
    match model.relay {
        RelayState::Off => (W::RelayOff.text(l).to_owned(), Tone::Neutral),
        RelayState::Idle => (W::RelayIdle.text(l).to_owned(), Tone::Neutral),
        RelayState::Connecting => (W::RelayConnecting.say(l, &at), Tone::Info),
        RelayState::Connected => (W::RelayConnected.say(l, &at), Tone::Success),
        RelayState::Unreachable => (W::RelayUnreachable.say(l, &at), Tone::Warning),
        RelayState::Refused => (W::RelayRefused.say(l, &at), Tone::Danger),
        RelayState::Insecure => (W::RelayInsecure.text(l).to_owned(), Tone::Danger),
        RelayState::NotOffered(_) => (W::RelayNotOffered.say(l, &at), Tone::Neutral),
    }
}

fn relay<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let (words, tone) = relay_words(model);
    if let RelayState::NotOffered(why) = model.relay {
        let reason = match why {
            RemoteNotOffered::NoRelay => W::ReasonNoRelay,
            RemoteNotOffered::Policy => W::ReasonPolicy,
            RemoteNotOffered::SignedOut => W::ReasonSignedOut,
        };
        return Callout::new("remote-relay", CalloutTone::Info, words, reason.text(l))
            .size_class(size)
            .build(t);
    }
    let line = row()
        .key("remote-relay")
        .role("group")
        .label(W::RelayTitle.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .items_center()
        .child(
            StatusDot::new("remote-relay-dot", tone, words.clone())
                .pulse(model.relay == RelayState::Connecting)
                .build(t),
        )
        .child(
            typography::meta(t, size, words)
                .key("remote-relay-words")
                .wrap()
                .live_region(LiveRegion::Polite),
        );
    if matches!(model.relay, RelayState::Unreachable | RelayState::Refused) {
        let retry = ButtonProps::new("remote-relay-retry", W::Retry.text(l))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |s: &mut S| send(s, I::Retry))
            .min_h(touch_height(t, size));
        return line.child(retry);
    }
    line
}

fn toggle<S: 'static>(t: &Tokens, model: &RemotePageModel, host: RemoteHost<'_, S>) -> El {
    let l = model.locale;
    let send = host.send;
    let help = if model.enabled {
        W::ToggleOn
    } else {
        W::ToggleOff
    };
    SwitchProps::new("remote-toggle", W::ToggleTitle.text(l), model.enabled)
        .description(help.text(l))
        .view(t, move |s: &mut S| send(s, I::Toggle))
}

fn ask_enable<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    layer: &mut Vec<El>,
) {
    let l = model.locale;
    let send = host.send;
    Dialog::new("remote-confirm", W::ConfirmTitle.text(l))
        .open(model.asking)
        .description(W::ConfirmText.text(l))
        .on_close(move |s: &mut S| send(s, I::CancelEnable))
        .action(
            DialogAction::new("remote-confirm-cancel", W::Cancel.text(l))
                .on_press(move |s: &mut S| send(s, I::CancelEnable)),
        )
        .action(
            DialogAction::new("remote-confirm-on", W::ConfirmOn.text(l))
                .kind(ActionKind::Primary)
                .on_press(move |s: &mut S| send(s, I::ConfirmEnable)),
        )
        .build(t, layer);
}

fn ask_revoke<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    layer: &mut Vec<El>,
) {
    let l = model.locale;
    let send = host.send;
    let (title, text) = match &model.revoking {
        Some(RevokeAsk::One(id)) => {
            let name = model
                .phones
                .iter()
                .find(|p| &p.id == id)
                .map_or("", |p| p.name.as_str());
            (
                W::RevokeTitle.say(l, &[("name", name)]),
                W::RevokeText.text(l).to_owned(),
            )
        },
        Some(RevokeAsk::All) => (
            W::RevokeAllTitle.text(l).to_owned(),
            W::RevokeAllText.say(l, &[("count", &model.phones.len().to_string())]),
        ),
        None => (W::Revoke.text(l).to_owned(), String::new()),
    };
    Dialog::new("remote-revoke", title)
        .open(model.revoking.is_some())
        .description(text)
        .on_close(move |s: &mut S| send(s, I::CancelRevoke))
        .action(
            DialogAction::new("remote-revoke-cancel", W::Cancel.text(l))
                .on_press(move |s: &mut S| send(s, I::CancelRevoke)),
        )
        .action(
            DialogAction::new("remote-revoke-confirm", W::Revoke.text(l))
                .kind(ActionKind::Danger)
                .on_press(move |s: &mut S| send(s, I::ConfirmRevoke)),
        )
        .build(t, layer);
}

pub fn remote_page<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let page = col()
        .key(REMOTE_PAGE_KEY)
        .role("region")
        .label(W::Title.text(model.locale))
        .w_full()
        .gap(t.layout.space.lg)
        .child(header(t, model, size));
    if let Some(state) = load(t, model, host, size) {
        return page.child(state);
    }
    ask_enable(t, model, host, layer);
    ask_revoke(t, model, host, layer);
    page.child(toggle(t, model, host))
        .child(relay(t, model, host, size))
        .children(live::remote_live(t, model, host.send, size))
        .children(pairing::section(t, model, host, size))
        .child(devices::section(t, model, host, size))
        .child(security::section(t, model, host, size))
}
