//! The pairing panel: Pair a phone while the panel is closed, then the QR
//! of the payload the host gives with the typed code beside it, the
//! countdown, a new code, copy and the steps for the phone; and the
//! creating, expired, refused and failed states.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::layout::hairline_frame;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::qr::QrView;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{
    PairingPanel, RemoteHost, RemoteIntent as I, RemotePageModel, ShownPairingCode, clock,
};
use crate::governance::touch_height;

type Send<S> = fn(&mut S, I);

// Why: the narrowest the code and the steps still read at beside the QR;
// a card narrower than the QR and this wraps the steps under it.
const BESIDE_MIN: f32 = 280.0;

fn button<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    kind: ButtonKind,
    (send, intent): (Send<S>, I),
    size: SizeClass,
) -> El {
    ButtonProps::new(key, label)
        .kind(kind)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn steps(t: &Tokens, model: &RemotePageModel, size: SizeClass) -> El {
    let l = model.locale;
    let step = |key: &str, words: String| typography::body(t, size, words).key(key).w_full().wrap();
    col()
        .key("remote-pair-steps")
        .w_full()
        .role("group")
        .label(W::PairSteps.text(l))
        .gap(t.layout.space.xs)
        .child(typography::item_title(t, size, W::PairSteps.text(l)).key("remote-pair-steps-title"))
        .child(step(
            "remote-pair-step-open",
            W::PairStepOpen.about(W::PairStepOpenUnnamed, l, &model.instance),
        ))
        .child(step(
            "remote-pair-step-scan",
            W::PairStepScan.text(l).to_owned(),
        ))
        .child(step(
            "remote-pair-step-compare",
            W::PairStepCompare.text(l).to_owned(),
        ))
}

fn shown_actions<S: 'static>(t: &Tokens, l: Locale, send: Send<S>, size: SizeClass) -> El {
    row()
        .gap(t.layout.space.sm)
        .child(button(
            t,
            ("remote-pair-refresh", W::PairRefresh.text(l)),
            ButtonKind::Secondary,
            (send, I::RefreshPairing),
            size,
        ))
        .child(button(
            t,
            ("remote-pair-close", W::PairClose.text(l)),
            ButtonKind::Primary,
            (send, I::ClosePairing),
            size,
        ))
}

// Why: one plate in both schemes: a hairline round the QR's quiet zone,
// so a light plate on a light card still reads as a plate.
fn qr_plate(t: &Tokens, code: &ShownPairingCode, l: Locale, size: SizeClass) -> El {
    let qr = QrView::new("remote-pair-qr", code.payload.clone())
        .label(W::PairQr.text(l))
        .locale(l)
        .size_class(size)
        .module(t.layout.space.xxs)
        .build(t);
    hairline_frame(
        t,
        row()
            .key("remote-pair-qr-plate")
            .radius(t.layout.control_radius),
    )
    .child(qr)
}

fn shown<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    code: &ShownPairingCode,
    send: Send<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let copy_word = if code.copied {
        W::PairCopied
    } else {
        W::PairCopy
    };
    let copy = button(
        t,
        ("remote-pair-copy", copy_word.text(l)),
        ButtonKind::Secondary,
        (send, I::CopyCode),
        size,
    );
    let qr = qr_plate(t, code, l, size);
    let typed = W::PairCode.say(l, &[("code", code.code.as_str())]);
    // Why: the label sits on its own line and the code, which has no break
    // in it, wraps anywhere so all of it reads inside the card; Copy keeps
    // its trailing edge.
    let code_row = col()
        .key("remote-pair-code-row")
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            typography::meta(t, size, W::PairCodeTitle.text(l))
                .key("remote-pair-code-title")
                .a11y_hidden(),
        )
        .child(
            row()
                .w_full()
                .gap(t.layout.space.sm)
                .center_y()
                .child(
                    typography::mono(t, size, code.code.clone())
                        .key("remote-pair-code")
                        .label(typed)
                        .grow(1.0)
                        .shrink()
                        .min_w(t.layout.space.none)
                        .wrap_anywhere(),
                )
                .child(copy),
        );
    let beside = col()
        .key("remote-pair-beside")
        .grow(1.0)
        .shrink()
        .min_w(BESIDE_MIN)
        .gap(t.layout.space.sm)
        .child(code_row)
        .child(
            typography::meta(
                t,
                size,
                W::PairExpires.say(l, &[("time", &clock(code.seconds_left))]),
            )
            .key("remote-pair-expires")
            .live_region(LiveRegion::Polite),
        )
        .child(steps(t, model, size))
        .child(shown_actions(t, l, send, size));
    // Why: the QR holds a small module so it stays beside the code and
    // steps at every width the two fit, keeping the actions above the fold.
    row()
        .items_start()
        .flex_wrap()
        .key("remote-pair-shown")
        .w_full()
        .gap(t.layout.space.lg)
        .child(qr)
        .child(beside)
}

fn panel<S: 'static>(t: &Tokens, model: &RemotePageModel, send: Send<S>, size: SizeClass) -> El {
    let l = model.locale;
    let refresh = move |s: &mut S| send(s, I::RefreshPairing);
    match &model.pairing {
        PairingPanel::Closed => row().key("remote-pair-start").child(button(
            t,
            ("remote-pair", W::Pair.text(l)),
            ButtonKind::Primary,
            (send, I::Pair),
            size,
        )),
        PairingPanel::Creating => Spinner::default()
            .label(W::PairCreating.text(l))
            .build(t)
            .key("remote-pair-creating"),
        PairingPanel::Shown(code) => shown(t, model, code, send, size),
        PairingPanel::Expired => InlineNotice::new("remote-pair-expired", W::PairExpired.text(l))
            .size_class(size)
            .action(W::PairRefresh.text(l), refresh)
            .build(t)
            .live_region(LiveRegion::Polite),
        PairingPanel::Refused => Callout::new(
            "remote-pair-refused",
            CalloutTone::Warning,
            W::Pair.text(l),
            W::PairRefused.about(W::PairRefusedUnnamed, l, &model.instance),
        )
        .size_class(size)
        .build(t),
        PairingPanel::Failed { reason } => Callout::new(
            "remote-pair-failed",
            CalloutTone::Danger,
            W::Pair.text(l),
            W::PairFailed.say(l, &[("reason", reason.as_str())]),
        )
        .size_class(size)
        .action(W::Retry.text(l), refresh)
        .build(t)
        .live_region(LiveRegion::Assertive),
    }
}

// Why: Pair keeps its intrinsic width at the leading edge; a disabled
// Pair says why it waits instead of standing as a dead bar.
pub(super) fn section<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> Option<El> {
    if !model.enabled {
        return None;
    }
    let l = model.locale;
    // Why: the card's own description does not wrap; the line is drawn
    // here, wrapped to the card, so it never runs past its edge.
    let card = Card::new("remote-pairing")
        .title(W::Pair.text(l), None)
        .child(
            typography::meta(
                t,
                size,
                W::PairText.about(W::PairTextUnnamed, l, &model.instance),
            )
            .key("remote-pairing-description")
            .w_full()
            .wrap(),
        );
    let card = if model.can_pair() || model.pairing != PairingPanel::Closed {
        card.child(panel(t, model, host.send, size))
    } else {
        let waiting = ButtonProps::new("remote-pair", W::Pair.text(l))
            .kind(ButtonKind::Primary)
            .disabled(true)
            .view(t, |_: &mut S| {})
            .min_h(touch_height(t, size));
        card.child(
            typography::meta(t, size, W::PairNeedsRelay.text(l))
                .key("remote-pair-waiting")
                .wrap(),
        )
        .action(waiting)
    };
    Some(card.build(t))
}
