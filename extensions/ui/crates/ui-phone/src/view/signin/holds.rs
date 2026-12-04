//! The steps that hold the sign-in: an update the instance requires, a
//! refusal no field fixes (the key review is in `key`), the first sync and its
//! failure, and a phone that cannot sign in at all.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, col, icon, row};
use systemprompt_ui_components::typography::{figure, meta};

use super::words::PhoneSignInWords as W;
use super::{Step, back, button, words};
use crate::model::{SignInProblem, SignInStage};
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

fn sign_out(c: &Ctx<'_>) -> El {
    button(
        c,
        ("signin-out", W::SignOut.text(c.locale)),
        ButtonKind::Ghost,
        |s: &mut PhoneState| {
            s.send(Intent::SignOut);
        },
    )
}

// Why: one version as a fact: what it is, then the number in the figure
// face so the two versions line up and read as values.
fn fact(c: &Ctx<'_>, key: &str, which: &str, value: String) -> El {
    let line = W::NamedValue.say(c.locale, &[("name", which), ("value", &value)]);
    col()
        .key(key.to_owned())
        .label(line)
        .w_full()
        .child(
            meta(c.t, c.size, which.to_owned())
                .color(c.t.phone.text_secondary)
                .a11y_hidden(),
        )
        .child(figure(c.t, c.size, value).a11y_hidden())
}

fn update(
    c: &Ctx<'_>,
    instance: &str,
    (floor, running): (&str, &str),
    location: Option<&String>,
) -> Step {
    let sp = &c.t.layout.space;
    let mark = icon(&glyphs::UPDATE, c.t.icons.lg)
        .key("update-mark")
        .color(c.t.phone.text_secondary)
        .a11y_hidden();
    let facts = row()
        .key("update-facts")
        .w_full()
        .gap(sp.lg)
        .child(fact(
            c,
            "update-running",
            W::ThisApp.text(c.locale),
            running.to_owned(),
        ))
        .child(fact(
            c,
            "update-floor",
            W::Accepts.text(c.locale),
            W::OrLater.say(c.locale, &[("floor", floor)]),
        ));
    let needs = if instance.is_empty() {
        W::UpdateBodyUnnamed.text(c.locale).to_owned()
    } else {
        W::UpdateBody.say(c.locale, &[("instance", instance)])
    };
    let mut body = vec![mark, words(c, needs), facts];
    let mut actions = Vec::new();
    // Why: with no update on offer the next step is the administrator's,
    // and checking again is the one thing the phone itself can do.
    let again_kind = location.map_or_else(
        || {
            body.push(words(c, W::AskForUpdate.text(c.locale).to_owned()).key("update-ask"));
            ButtonKind::Primary
        },
        |location| {
            let location = location.clone();
            actions.push(button(
                c,
                ("update", W::GetUpdate.text(c.locale)),
                ButtonKind::Primary,
                move |s: &mut PhoneState| s.platform().open_url(&location),
            ));
            ButtonKind::Secondary
        },
    );
    actions.push(button(
        c,
        ("check-again", W::CheckAgain.text(c.locale)),
        again_kind,
        PhoneState::submit_address,
    ));
    actions.push(back(c, W::OtherInstance.text(c.locale)));
    Step {
        heading: W::UpdateTitle.text(c.locale).to_owned(),
        body,
        actions,
    }
}

fn problem(c: &Ctx<'_>, locale: Locale, problem: &SignInProblem) -> Step {
    match problem {
        SignInProblem::Denied { instance } => super::lapse::denied(c, locale, instance),
        SignInProblem::CleartextRefused { address } => Step {
            heading: W::NotSecureTitle.text(c.locale).to_owned(),
            body: vec![words(
                c,
                W::NotSecureBody.say(c.locale, &[("address", address)]),
            )],
            actions: vec![button(
                c,
                ("signin-back", W::OtherAddress.text(c.locale)),
                ButtonKind::Primary,
                |s: &mut PhoneState| s.signin = SignInStage::default(),
            )],
        },
        SignInProblem::CertificateRefused { address } => {
            let again = address.clone();
            Step {
                heading: W::CertificateTitle.text(c.locale).to_owned(),
                body: vec![words(
                    c,
                    W::CertificateBody.say(c.locale, &[("address", address)]),
                )],
                actions: vec![
                    button(
                        c,
                        ("retry", W::TryAgain.text(c.locale)),
                        ButtonKind::Primary,
                        move |s: &mut PhoneState| {
                            s.send(Intent::SubmitAddress(again.clone()));
                        },
                    ),
                    back(c, W::OtherInstance.text(c.locale)),
                ],
            }
        },
        SignInProblem::Incompatible { missing } => {
            let copy = if missing.is_empty() {
                W::TooOld.text(c.locale).to_owned()
            } else {
                W::Missing.say(c.locale, &[("missing", &missing.join(", "))])
            };
            let leave = if missing.is_empty() {
                back(c, W::OtherInstance.text(c.locale))
            } else {
                sign_out(c)
            };
            Step {
                heading: W::CannotSignInHere.text(c.locale).to_owned(),
                body: vec![words(c, copy)],
                actions: vec![leave],
            }
        },
    }
}

pub(super) fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    match &s.signin {
        SignInStage::Update {
            floor,
            running,
            update: location,
        } => update(
            c,
            s.instance.as_deref().unwrap_or_default(),
            (floor, running),
            location.as_ref(),
        ),
        SignInStage::Trust { offered, pinned } => super::key::review(
            c,
            s.instance.as_deref().unwrap_or_default(),
            offered,
            pinned.as_ref(),
        ),
        SignInStage::Problem(refused) => problem(c, s.locale, refused),
        SignInStage::Lapsed { instance, address } => {
            super::lapse::lapsed(c, s.locale, instance, address)
        },
        SignInStage::SyncFailed { cause } => Step {
            heading: W::WorkspaceNotLoaded.text(c.locale).to_owned(),
            body: vec![
                Callout::new(
                    "sync-failed",
                    CalloutTone::Danger,
                    W::FirstSyncFailed.text(c.locale),
                    cause.clone(),
                )
                .size_class(c.size)
                .build(c.t),
            ],
            actions: vec![
                button(
                    c,
                    ("retry", W::TryAgain.text(c.locale)),
                    ButtonKind::Primary,
                    |s: &mut PhoneState| {
                        s.send(Intent::SyncNow);
                    },
                ),
                sign_out(c),
            ],
        },
        SignInStage::Unavailable { cause } => Step {
            heading: W::NotAvailable.text(c.locale).to_owned(),
            body: vec![
                Callout::new(
                    "problem",
                    CalloutTone::Danger,
                    W::PhoneCannot.text(c.locale),
                    cause.clone(),
                )
                .next_step(W::AskOrSupported.text(c.locale))
                .size_class(c.size)
                .build(c.t),
            ],
            actions: Vec::new(),
        },
        _ => Step {
            heading: W::GettingWorkspace.text(c.locale).to_owned(),
            body: vec![
                words(c, W::ReadingAllowed.text(c.locale).to_owned()),
                Spinner::new()
                    .label(W::Syncing.text(c.locale))
                    .reduced_motion(c.reduced)
                    .build(c.t),
            ],
            actions: Vec::new(),
        },
    }
}
