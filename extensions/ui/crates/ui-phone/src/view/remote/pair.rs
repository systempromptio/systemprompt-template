//! Pairing with a desktop: scan its code through the camera or type it, see
//! the desktop's instance and key and name it before pairing, and the
//! reasons a code is refused.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography::{TextRole, mono, role};

use super::super::Ctx;
use super::frame::{button, page, press, say, status, word};
use super::words::PhoneRemoteWords as W;
use crate::clock::absolute;
use crate::state::remote::{
    PhoneRemoteHost, PhoneRemoteState, RemotePairFailure, RemotePairOffer, RemotePairStep,
};

fn body_text(c: &Ctx<'_>, key: &str, words: String) -> El {
    role(c.t, c.size, TextRole::Body, words.clone())
        .key(key.to_owned())
        .label(words)
        .wrap()
        .w_full()
}

fn actions(c: &Ctx<'_>, key: &str, children: Vec<El>) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .gap(c.t.layout.space.sm)
        .children(children.into_iter().map(|b| b.grow(1.0)))
}

fn enter<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> Vec<El> {
    let empty = r.code.text.trim().is_empty();
    vec![
        body_text(c, "pair-lead", word(r, W::PairLead).to_owned()),
        button::<S>(
            c,
            ("pair-scan".to_owned(), word(r, W::Scan)),
            ButtonKind::Primary,
            PhoneRemoteState::scan,
        ),
        TextFieldProps::new("pair-code", word(r, W::CodeLabel))
            .placeholder(word(r, W::CodePlaceholder))
            .view(c.t, &r.code, |s: &mut S| &mut s.remote().code),
        actions(
            c,
            "pair-enter-actions",
            vec![
                button::<S>(
                    c,
                    ("pair-cancel".to_owned(), word(r, W::Cancel)),
                    ButtonKind::Ghost,
                    PhoneRemoteState::cancel_pairing,
                ),
                super::super::touch(
                    systemprompt_ui_components::button::ButtonProps::new(
                        "pair-read",
                        word(r, W::ReadCode),
                    )
                    .size(super::super::control(c.size))
                    .kind(ButtonKind::Secondary)
                    .disabled(empty)
                    .view(c.t, press::<S>(PhoneRemoteState::read_code)),
                    c,
                ),
            ],
        ),
    ]
}

fn confirm<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    offer: &RemotePairOffer,
) -> Vec<El> {
    let time = absolute(offer.expires);
    let key_line = say(r, W::Fingerprint, &[("fingerprint", &offer.fingerprint)]);
    vec![
        role(
            c.t,
            c.size,
            TextRole::SectionTitle,
            word(r, W::ConfirmTitle),
        )
        .key("pair-confirm-title")
        .role("heading"),
        body_text(
            c,
            "pair-confirm-lead",
            say(r, W::ConfirmLead, &[("time", &time)]),
        ),
        body_text(
            c,
            "pair-instance",
            say(r, W::Instance, &[("instance", &offer.instance)]),
        ),
        mono(c.t, c.size, key_line.clone())
            .key("pair-fingerprint")
            .label(key_line)
            .wrap()
            .w_full(),
        TextFieldProps::new("pair-name", word(r, W::NameLabel))
            .placeholder(word(r, W::NamePlaceholder))
            .view(c.t, &r.name, |s: &mut S| &mut s.remote().name),
        actions(
            c,
            "pair-confirm-actions",
            vec![
                button::<S>(
                    c,
                    ("pair-confirm-cancel".to_owned(), word(r, W::Cancel)),
                    ButtonKind::Secondary,
                    PhoneRemoteState::cancel_pairing,
                ),
                button::<S>(
                    c,
                    ("pair-confirm".to_owned(), word(r, W::Pair)),
                    ButtonKind::Primary,
                    PhoneRemoteState::confirm_pair,
                ),
            ],
        ),
    ]
}

fn failure_words(r: &PhoneRemoteState, failure: &RemotePairFailure) -> String {
    match failure {
        RemotePairFailure::Expired => word(r, W::Expired).to_owned(),
        RemotePairFailure::AlreadyUsed => word(r, W::AlreadyUsed).to_owned(),
        RemotePairFailure::WrongInstance { expected, found } => say(
            r,
            W::WrongInstance,
            &[("expected", expected), ("found", found)],
        ),
        RemotePairFailure::RelayUnreachable => word(r, W::RelayUnreachable).to_owned(),
        RemotePairFailure::Unreadable => word(r, W::Unreadable).to_owned(),
        RemotePairFailure::CameraDenied => word(r, W::CameraDenied).to_owned(),
    }
}

fn failed<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    failure: &RemotePairFailure,
) -> Vec<El> {
    vec![
        Callout::new(
            "pair-failed",
            CalloutTone::Danger,
            word(r, W::FailedTitle),
            failure_words(r, failure),
        )
        .size_class(c.size)
        .action(
            word(r, W::TryAgain),
            press::<S>(PhoneRemoteState::retry_pairing),
        )
        .build(c.t),
        button::<S>(
            c,
            ("pair-failed-cancel".to_owned(), word(r, W::Cancel)),
            ButtonKind::Ghost,
            PhoneRemoteState::cancel_pairing,
        ),
    ]
}

pub(super) fn pair<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let children = match &r.step {
        RemotePairStep::Enter => enter::<S>(c, r),
        RemotePairStep::Reading => vec![status(
            c,
            "pair-reading",
            word(r, W::Reading).to_owned(),
            true,
        )],
        RemotePairStep::Confirm(offer) => confirm::<S>(c, r, offer),
        RemotePairStep::Pairing => vec![status(
            c,
            "pair-pairing",
            word(r, W::Pairing).to_owned(),
            true,
        )],
        RemotePairStep::Failed(failure) => failed::<S>(c, r, failure),
    };
    page::<S>(c, r, ("remote-pair", true), children, None)
}
