//! The steps that hold the sign-in: an update the instance requires, a
//! refusal no field fixes (the key review is in `key`), the first sync and its
//! failure, and a phone that cannot sign in at all.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::El;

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
        SignInStage::Trust { offered, pinned } => super::key::review(
            c,
            s.instance.as_deref().unwrap_or_default(),
            offered,
            pinned.as_ref(),
        ),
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
