//! The remote control page on the page scaffold: its title and one line,
//! the load states, a notice when the instance offers none, the connection
//! card (the switch and the relay's state), then the live line, pairing,
//! the paired phones and security; the two questions go on the layer.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::page::{self, Measure, Page, form_row, section_card};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{
    RelayState, RemoteHost, RemoteIntent as I, RemoteLoad, RemoteNotOffered, RemotePageModel,
    RevokeAsk, devices, live, log, pairing, security,
};
use crate::governance::touch_height;

pub const REMOTE_PAGE_KEY: &str = "remote-page";

// Why: the skeleton stands in for the connection card and the first rows
// below it.
const LOADING_ROWS: usize = 3;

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
        RemoteLoad::Loading => {
            page::loading(t, "remote-loading", (RowKind::Subtitled, LOADING_ROWS), l)
        },
        RemoteLoad::Offline => InlineNotice::new("remote-offline", W::Offline.text(l))
            .size_class(size)
            .build(t)
            .live_region(LiveRegion::Polite),
        RemoteLoad::Failed { reason } => {
            let retry = ButtonProps::new("remote-retry", W::Retry.text(l))
                .kind(ButtonKind::Secondary)
                .view(t, move |s: &mut S| send(s, I::Retry))
                .min_h(touch_height(t, size));
            page::failed(
                t,
                (
                    "remote-failed",
                    W::UnavailableTitle.text(l),
                    reason.as_str(),
                ),
                size,
                retry,
                l,
            )
        },
    })
}

fn relay_words(model: &RemotePageModel) -> (String, Tone) {
    let l = model.locale;
    let at = |named: W, unnamed: W| named.about(unnamed, l, &model.instance);
    match model.relay {
        RelayState::Off => (W::RelayOff.text(l).to_owned(), Tone::Neutral),
        RelayState::Idle => (W::RelayIdle.text(l).to_owned(), Tone::Neutral),
        RelayState::Connecting => (
            at(W::RelayConnecting, W::RelayConnectingUnnamed),
            Tone::Info,
        ),
        RelayState::Connected => (
            at(W::RelayConnected, W::RelayConnectedUnnamed),
            Tone::Success,
        ),
        RelayState::Unreachable => (
            at(W::RelayUnreachable, W::RelayUnreachableUnnamed),
            Tone::Warning,
        ),
        RelayState::Refused => (at(W::RelayRefused, W::RelayRefusedUnnamed), Tone::Danger),
        RelayState::Insecure => (W::RelayInsecure.text(l).to_owned(), Tone::Danger),
        RelayState::NotOffered(_) => (
            at(W::RelayNotOffered, W::RelayNotOfferedUnnamed),
            Tone::Neutral,
        ),
    }
}

// Why: an instance that offers no remote control is said once, as a
// notice above the sections, not as a status row.
fn not_offered(t: &Tokens, model: &RemotePageModel, size: SizeClass) -> Option<El> {
    let RelayState::NotOffered(why) = model.relay else {
        return None;
    };
    let l = model.locale;
    let reason = match why {
        RemoteNotOffered::NoRelay => W::ReasonNoRelay,
        RemoteNotOffered::Policy => W::ReasonPolicy,
        RemoteNotOffered::SignedOut => W::ReasonSignedOut,
    };
    let (words, _) = relay_words(model);
    Some(
        Callout::new("remote-relay", CalloutTone::Info, words, reason.text(l))
            .size_class(size)
            .build(t),
    )
}

fn relay_line<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> Option<El> {
    if matches!(model.relay, RelayState::NotOffered(_)) {
        return None;
    }
    let l = model.locale;
    let send = host.send;
    let (words, tone) = relay_words(model);
    let retry = matches!(model.relay, RelayState::Unreachable | RelayState::Refused).then(|| {
        ButtonProps::new("remote-relay-retry", W::Retry.text(l))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |s: &mut S| send(s, I::Retry))
            .min_h(touch_height(t, size))
    });
    let status = row()
        .key("remote-relay-status")
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            StatusDot::new("remote-relay-dot", tone, words.clone())
                .pulse(model.relay == RelayState::Connecting)
                .build(t),
        )
        .child(
            typography::body(t, size, words)
                .key("remote-relay-words")
                .wrap()
                .live_region(LiveRegion::Polite),
        );
    let line = form_row(
        t,
        size,
        ("remote-relay", W::RelayTitle.text(l), None),
        status.children(retry),
    );
    Some(line)
}

// Why: the switch and the connection it opens read as one group of
// settings, the switch's words leading and the control trailing.
fn connection<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let help = if model.enabled {
        W::ToggleOn
    } else {
        W::ToggleOff
    };
    let toggle = SwitchProps::new("remote-toggle", W::ToggleTitle.text(l), model.enabled)
        .description(help.text(l))
        .row(t, size, move |s: &mut S| send(s, I::Toggle));
    let mut rows = vec![toggle];
    rows.extend(relay_line(t, model, host, size));
    section_card(t, "remote-connection", (None, None), rows)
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
    let l = model.locale;
    let page = Page::new(REMOTE_PAGE_KEY, W::Title.text(l))
        .description(W::Description.text(l))
        .measure(Measure::Form)
        .size_class(size)
        .locale(l);
    if let Some(state) = load(t, model, host, size) {
        return page.child(state).build(t);
    }
    ask_enable(t, model, host, layer);
    ask_revoke(t, model, host, layer);
    page.children(not_offered(t, model, size))
        .child(connection(t, model, host, size))
        .children(live::remote_live(t, model, host.send, size))
        .children(pairing::section(t, model, host, size))
        .child(devices::section(t, model, host, size))
        .child(log::section(t, model, host, size))
        .child(security::section(t, model, host, size))
        .build(t)
}
