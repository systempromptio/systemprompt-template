//! The steps that hold the sign-in: an update the instance requires, the
//! instance's key to trust (both fingerprints when it changed), a refusal
//! no field fixes, the first sync and its failure, and a phone that cannot
//! sign in at all.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::mono;

use super::{Step, back, button, words};
use crate::model::{SignInProblem, SignInStage};
use crate::state::{Intent, PhoneState};
use crate::view::Ctx;

fn sign_out(c: &Ctx<'_>) -> El {
    button(
        c,
        ("signin-out", "Sign out"),
        ButtonKind::Ghost,
        |s: &mut PhoneState| {
            s.send(Intent::SignOut);
        },
    )
}

fn fingerprint(c: &Ctx<'_>, key: &str, label: &str, value: &str) -> El {
    col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(c.t.layout.space.xxs)
        .label(format!("{label}: {value}"))
        .child(
            words(c, label.to_owned())
                .key(format!("{key}-label"))
                .a11y_hidden(),
        )
        .child(
            mono(c.t, c.size, value.to_owned())
                .key(key.to_owned())
                .wrap()
                .a11y_hidden(),
        )
}

fn update(c: &Ctx<'_>, floor: &str, running: &str, location: Option<&String>) -> Step {
    let mut actions = Vec::new();
    if let Some(location) = location {
        let location = location.clone();
        actions.push(button(
            c,
            ("update", "Update the app"),
            ButtonKind::Primary,
            move |s: &mut PhoneState| s.platform().open_url(&location),
        ));
    }
    actions.push(back(c, "Use another instance"));
    Step {
        heading: "Update the app".to_owned(),
        body: vec![words(
            c,
            format!(
                "This instance needs version {floor} or later. This phone has {running}. Update the app, then sign in."
            ),
        )],
        actions,
    }
}

fn trust(c: &Ctx<'_>, offered: &str, pinned: Option<&String>) -> Step {
    let mut body = Vec::new();
    let heading = if let Some(pinned) = pinned {
        body.push(words(
            c,
            "The key this instance signs with is not the one this phone trusted. Trust the new one only if your administrator says it changed.".to_owned(),
        ));
        body.push(fingerprint(
            c,
            "fingerprint-pinned",
            "Trusted before",
            pinned,
        ));
        body.push(fingerprint(c, "fingerprint", "Offered now", offered));
        "The instance's key changed"
    } else {
        body.push(words(
            c,
            "Check that this fingerprint matches the one your administrator gave you.".to_owned(),
        ));
        body.push(fingerprint(c, "fingerprint", "Fingerprint", offered));
        "Trust this instance"
    };
    Step {
        heading: heading.to_owned(),
        body,
        actions: vec![
            button(
                c,
                ("trust", "Trust"),
                ButtonKind::Primary,
                |s: &mut PhoneState| {
                    s.send(Intent::TrustKey);
                },
            ),
            sign_out(c),
        ],
    }
}

fn problem(c: &Ctx<'_>, problem: &SignInProblem) -> Step {
    match problem {
        SignInProblem::CleartextRefused { address } => Step {
            heading: "This address is not secure".to_owned(),
            body: vec![words(
                c,
                format!(
                    "{address} uses plain HTTP, which this app does not allow. Use the instance's https address."
                ),
            )],
            actions: vec![button(
                c,
                ("signin-back", "Use another address"),
                ButtonKind::Primary,
                |s: &mut PhoneState| s.signin = SignInStage::default(),
            )],
        },
        SignInProblem::CertificateRefused { address } => {
            let again = address.clone();
            Step {
                heading: "The instance's certificate was refused".to_owned(),
                body: vec![words(
                    c,
                    format!(
                        "This phone does not trust the certificate {address} presents. Ask your administrator, then try again."
                    ),
                )],
                actions: vec![
                    button(
                        c,
                        ("retry", "Try again"),
                        ButtonKind::Primary,
                        move |s: &mut PhoneState| {
                            s.send(Intent::SubmitAddress(again.clone()));
                        },
                    ),
                    back(c, "Use another instance"),
                ],
            }
        },
        SignInProblem::Incompatible { missing } => {
            let mut copy =
                "This app is too old for the instance. Update the app, then sign in.".to_owned();
            if !missing.is_empty() {
                copy = format!(
                    "This app does not have what the instance needs on the phone: {}. Update the app, then sign in.",
                    missing.join(", ")
                );
            }
            let leave = if missing.is_empty() {
                back(c, "Use another instance")
            } else {
                sign_out(c)
            };
            Step {
                heading: "This app cannot sign in here".to_owned(),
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
        } => update(c, floor, running, location.as_ref()),
        SignInStage::Trust { offered, pinned } => trust(c, offered, pinned.as_ref()),
        SignInStage::Problem(refused) => problem(c, refused),
        SignInStage::SyncFailed { cause } => Step {
            heading: "Your workspace did not load".to_owned(),
            body: vec![
                Callout::new(
                    "sync-failed",
                    CalloutTone::Danger,
                    "The first sync failed",
                    cause.clone(),
                )
                .size_class(c.size)
                .build(c.t),
            ],
            actions: vec![
                button(
                    c,
                    ("retry", "Try again"),
                    ButtonKind::Primary,
                    |s: &mut PhoneState| {
                        s.send(Intent::SyncNow);
                    },
                ),
                sign_out(c),
            ],
        },
        SignInStage::Unavailable { cause } => Step {
            heading: "Sign-in is not available".to_owned(),
            body: vec![
                Callout::new(
                    "problem",
                    CalloutTone::Danger,
                    "This phone cannot sign in",
                    cause.clone(),
                )
                .next_step("Ask your administrator, or use a supported device.")
                .size_class(c.size)
                .build(c.t),
            ],
            actions: Vec::new(),
        },
        _ => Step {
            heading: "Getting your workspace".to_owned(),
            body: vec![
                words(
                    c,
                    "Reading what this instance lets you do on the phone.".to_owned(),
                ),
                Spinner::new()
                    .label("Syncing")
                    .reduced_motion(c.reduced)
                    .build(c.t),
            ],
            actions: Vec::new(),
        },
    }
}
