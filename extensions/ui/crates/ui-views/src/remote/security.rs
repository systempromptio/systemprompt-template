//! The security card: this computer's key in mono to compare on the phone
//! with what to do when it differs, what a phone can and cannot do as meta
//! lines, hairlines between them, and the warning above them when a paired
//! phone's key has changed.

use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::divided;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;

use super::words::RemoteWords as W;
use super::{RemoteHost, RemoteIntent as I, RemotePageModel};

fn fact(t: &Tokens, size: SizeClass, key: &str, children: Vec<El>) -> El {
    let s = &t.layout.space;
    col()
        .key(format!("{key}-row"))
        .w_full()
        .min_h(size.row_height(t))
        .py(s.xs)
        .gap(s.xxs)
        .children(children)
}

pub(super) fn section<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    host: RemoteHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let meta = |key: &str, words: &str| typography::meta(t, size, words).key(key).wrap();
    let mut card = Card::new("remote-security").title(W::SecurityTitle.text(l), None);
    if let Some(name) = &model.key_changed {
        card = card.child(
            Callout::new(
                "remote-key-changed",
                CalloutTone::Danger,
                W::KeyChangedTitle.say(l, &[("name", name.as_str())]),
                W::KeyChangedText.text(l),
            )
            .size_class(size)
            .action(W::KeyChangedAck.text(l), move |s: &mut S| {
                send(s, I::AcknowledgeKey);
            })
            .build(t)
            .live_region(LiveRegion::Assertive),
        );
    }
    let mut rows = Vec::new();
    if let Some(fingerprint) = &model.fingerprint {
        rows.push(fact(
            t,
            size,
            "remote-fingerprint",
            vec![
                typography::mono(
                    t,
                    size,
                    W::Fingerprint.say(l, &[("fingerprint", fingerprint.as_str())]),
                )
                .key("remote-fingerprint")
                .wrap(),
                meta("remote-fingerprint-hint", W::FingerprintHint.text(l)),
            ],
        ));
    }
    rows.push(fact(
        t,
        size,
        "remote-can",
        vec![meta("remote-can", W::CanDo.text(l))],
    ));
    rows.push(fact(
        t,
        size,
        "remote-cannot",
        vec![meta("remote-cannot", W::CannotDo.text(l))],
    ));
    card.child(col().key("remote-security-rows").w_full().children(divided(
        t,
        "remote-security",
        rows,
    )))
    .build(t)
}
