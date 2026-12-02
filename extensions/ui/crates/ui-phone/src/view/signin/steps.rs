//! The steps that lead to a sign-in: the address, the managed address, the
//! ways to sign in, the browser, a restore, and the pairing code with the
//! camera's reason, scan and refusal.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, InputMode, Tx};

use super::{Step, action, back, button, words};
use crate::model::{Camera, SignInStage};
use crate::state::{Intent, PhoneState};
use crate::view::{Ctx, control};

fn primary(
    c: &Ctx<'_>,
    (key, label): (&str, &str),
    checking: bool,
    press: fn(&mut PhoneState),
) -> El {
    action(
        c,
        ButtonProps::new(key, label)
            .size(control(c.size))
            .kind(ButtonKind::Primary)
            .default_action()
            .busy(checking)
            .disabled(checking)
            .view(c.t, press),
    )
}

fn address(c: &Ctx<'_>, s: &PhoneState, checking: bool, problem: Option<&String>) -> Step {
    Step {
        heading: "Sign in".to_owned(),
        body: vec![
            words(
                c,
                "Type the address of your organisation's instance.".to_owned(),
            ),
            TextFieldProps::new("address", "Instance address")
                .placeholder("acme.systemprompt.io")
                .error(problem.cloned())
                .view_with(
                    c.t,
                    &s.address,
                    |s: &mut PhoneState| &mut s.address,
                    |input| {
                        input
                            .input_mode(InputMode::Url)
                            .on_submit(|s: &mut PhoneState, _: &mut Tx| s.submit_address())
                    },
                ),
        ],
        actions: vec![primary(
            c,
            ("continue", "Continue"),
            checking,
            PhoneState::submit_address,
        )],
    }
}

fn managed(c: &Ctx<'_>, address: &str, checking: bool, problem: Option<&String>) -> Step {
    let mut body = vec![words(
        c,
        format!("Your organisation manages this phone. It signs in to {address}."),
    )];
    if let Some(why) = problem {
        body.push(
            Callout::new(
                "managed-problem",
                CalloutTone::Danger,
                "Sign-in stopped",
                why.clone(),
            )
            .size_class(c.size)
            .build(c.t),
        );
    }
    let locked = address.to_owned();
    Step {
        heading: "Sign in".to_owned(),
        body,
        actions: vec![action(
            c,
            ButtonProps::new("continue", "Continue")
                .size(control(c.size))
                .kind(ButtonKind::Primary)
                .default_action()
                .busy(checking)
                .disabled(checking)
                .view(c.t, move |s: &mut PhoneState| {
                    s.send(Intent::SubmitAddress(locked.clone()));
                }),
        )],
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn pairing(c: &Ctx<'_>, s: &PhoneState, checking: bool, problem: Option<&String>) -> Step {
    let heading = "Enter the pairing code".to_owned();
    let typed = || {
        TextFieldProps::new("pairing-code", "Pairing code")
            .placeholder("KQ7-4MZ")
            .error(problem.cloned())
            .view_with(
                c.t,
                &s.pairing,
                |s: &mut PhoneState| &mut s.pairing,
                |input| input.on_submit(|s: &mut PhoneState, _: &mut Tx| s.submit_pairing()),
            )
    };
    let type_instead = || {
        button(
            c,
            ("type-code", "Type the code instead"),
            ButtonKind::Secondary,
            PhoneState::type_pairing_code,
        )
    };
    match s.camera {
        Camera::Rationale => Step {
            heading,
            body: vec![words(
                c,
                "The camera reads the code your computer shows. Nothing else it sees is kept."
                    .to_owned(),
            )],
            actions: vec![
                button(
                    c,
                    ("camera-allow", "Use the camera"),
                    ButtonKind::Primary,
                    PhoneState::allow_camera,
                ),
                type_instead(),
            ],
        },
        Camera::Scanning => Step {
            heading,
            body: vec![
                words(c, "Point the camera at the code on your computer.".to_owned()),
                Spinner::new()
                    .label("Scanning")
                    .reduced_motion(c.reduced)
                    .build(c.t),
            ],
            actions: vec![type_instead()],
        },
        Camera::Denied => Step {
            heading,
            body: vec![
                Callout::new(
                    "camera-denied",
                    CalloutTone::Warning,
                    "The camera is off for this app",
                    "Type the code your computer shows instead.",
                )
                .size_class(c.size)
                .build(c.t),
                typed(),
            ],
            actions: vec![
                primary(c, ("pair", "Sign in"), checking, PhoneState::submit_pairing),
                back(c, "Back"),
            ],
        },
        Camera::Off => Step {
            heading,
            body: vec![
                words(
                    c,
                    "On your computer, open Devices on the instance, then type or scan the code it shows."
                        .to_owned(),
                ),
                typed(),
            ],
            actions: vec![
                primary(c, ("pair", "Sign in"), checking, PhoneState::submit_pairing),
                button(c, ("scan", "Scan the code"), ButtonKind::Secondary, PhoneState::scan_pairing),
                back(c, "Back"),
            ],
        },
    }
}

fn waiting(c: &Ctx<'_>, heading: &str, copy: String, spinner: &str) -> (String, Vec<El>) {
    (
        heading.to_owned(),
        vec![
            words(c, copy),
            Spinner::new()
                .label(spinner)
                .reduced_motion(c.reduced)
                .build(c.t),
        ],
    )
}

pub(super) fn step(c: &Ctx<'_>, s: &PhoneState) -> Step {
    match &s.signin {
        SignInStage::Managed {
            address,
            checking,
            problem,
        } => managed(c, address, *checking, problem.as_ref()),
        SignInStage::Options {
            instance,
            browser,
            pairing,
        } => {
            let mut actions = Vec::new();
            if *browser {
                actions.push(button(
                    c,
                    ("browser", "Continue in the browser"),
                    ButtonKind::Primary,
                    |s: &mut PhoneState| s.send(Intent::ChooseBrowser),
                ));
            }
            if *pairing {
                actions.push(button(
                    c,
                    ("pairing", "Use a pairing code"),
                    ButtonKind::Secondary,
                    |s: &mut PhoneState| s.send(Intent::ChoosePairing),
                ));
            }
            actions.push(back(c, "Use another instance"));
            Step {
                heading: format!("Sign in to {instance}"),
                body: vec![words(c, "Choose how to sign in.".to_owned())],
                actions,
            }
        },
        SignInStage::Browser { instance } => {
            let (heading, body) = waiting(
                c,
                "Finish in the browser",
                format!(
                    "Sign in to {instance} in the browser sheet. This screen goes on when it returns."
                ),
                "Waiting for the browser",
            );
            Step {
                heading,
                body,
                actions: vec![
                    button(
                        c,
                        ("browser-again", "Open the browser again"),
                        ButtonKind::Secondary,
                        |s: &mut PhoneState| s.send(Intent::ChooseBrowser),
                    ),
                    back(c, "Back"),
                ],
            }
        },
        SignInStage::Restoring { instance } => {
            let (heading, body) = waiting(
                c,
                "Signing you in again",
                format!("Opening the sign-in to {instance} this phone keeps."),
                "Restoring the sign-in",
            );
            Step {
                heading,
                body,
                actions: Vec::new(),
            }
        },
        SignInStage::Pairing { checking, problem } => pairing(c, s, *checking, problem.as_ref()),
        SignInStage::Address { checking, problem } => address(c, s, *checking, problem.as_ref()),
        _ => address(c, s, false, None),
    }
}
