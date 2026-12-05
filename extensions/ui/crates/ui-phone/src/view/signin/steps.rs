//! The steps that lead to a sign-in: the address, the managed address, the
//! ways to sign in, the browser, a restore, and the pairing code with the
//! camera's reason, scan and refusal.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, InputMode, LiveRegion, Tx};

use super::words::PhoneSignInWords as W;
use super::{Step, action, back, button, words};
use crate::model::{Camera, SignInStage};
use crate::state::{Intent, PhoneState};
use crate::view::{Ctx, control};

// Why: a busy button with no glyph lays its spinner over its words and
// hides them; with a glyph the spinner takes the glyph's slot and the words
// stay, so a person waiting reads what the phone is doing.
fn labelled_while_busy(props: ButtonProps, busy: bool) -> ButtonProps {
    if busy {
        props.glyph(&glyphs::REFRESH)
    } else {
        props
    }
}

fn primary(
    c: &Ctx<'_>,
    (key, label): (&str, &str),
    checking: bool,
    press: fn(&mut PhoneState),
) -> El {
    let props = ButtonProps::new(key, label)
        .size(control(c.size))
        .kind(ButtonKind::Primary)
        .default_action()
        .busy(checking)
        .disabled(checking);
    action(c, labelled_while_busy(props, checking).view(c.t, press))
}

fn address(c: &Ctx<'_>, s: &PhoneState, checking: bool, problem: Option<&String>) -> Step {
    Step {
        heading: W::SignIn.text(c.locale).to_owned(),
        body: vec![
            words(c, W::TypeAddress.text(c.locale).to_owned()),
            TextFieldProps::new("address", W::InstanceAddress.text(c.locale))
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
            ("continue", W::Continue.text(c.locale)),
            checking,
            PhoneState::submit_address,
        )],
    }
}

fn managed(c: &Ctx<'_>, address: &str, checking: bool, problem: Option<&String>) -> Step {
    let mut body = vec![words(c, W::Managed.say(c.locale, &[("address", address)]))];
    if let Some(why) = problem {
        body.push(
            Callout::new(
                "managed-problem",
                CalloutTone::Danger,
                W::Stopped.text(c.locale),
                why.clone(),
            )
            .size_class(c.size)
            .build(c.t)
            .label(why.clone())
            .live_region(LiveRegion::Assertive),
        );
    }
    let locked = address.to_owned();
    Step {
        heading: W::SignIn.text(c.locale).to_owned(),
        body,
        actions: vec![action(
            c,
            labelled_while_busy(
                ButtonProps::new("continue", W::Continue.text(c.locale))
                    .size(control(c.size))
                    .kind(ButtonKind::Primary)
                    .default_action()
                    .busy(checking)
                    .disabled(checking),
                checking,
            )
            .view(c.t, move |s: &mut PhoneState| {
                s.send(Intent::SubmitAddress(locked.clone()));
            }),
        )],
    }
}

fn pairing_code(c: &Ctx<'_>, s: &PhoneState, problem: Option<&String>) -> El {
    TextFieldProps::new("pairing-code", W::PairingCode.text(c.locale))
        .placeholder("KQ7-4MZ")
        .error(problem.cloned())
        .view_with(
            c.t,
            &s.pairing,
            |s: &mut PhoneState| &mut s.pairing,
            |input| {
                input
                    .input_mode(InputMode::Url)
                    .on_submit(|s: &mut PhoneState, _: &mut Tx| s.submit_pairing())
            },
        )
}

fn type_instead(c: &Ctx<'_>) -> El {
    button(
        c,
        ("type-code", W::TypeCodeInstead.text(c.locale)),
        ButtonKind::Secondary,
        PhoneState::type_pairing_code,
    )
}

fn pairing(c: &Ctx<'_>, s: &PhoneState, checking: bool, problem: Option<&String>) -> Step {
    let heading = W::EnterPairingCode.text(c.locale).to_owned();
    let typed = || pairing_code(c, s, problem);
    match s.camera {
        Camera::Rationale => Step {
            heading,
            body: vec![words(c, W::CameraReason.text(c.locale).to_owned())],
            actions: vec![
                button(
                    c,
                    ("camera-allow", W::UseCamera.text(c.locale)),
                    ButtonKind::Primary,
                    PhoneState::allow_camera,
                ),
                type_instead(c),
            ],
        },
        Camera::Scanning => Step {
            heading,
            body: vec![
                words(c, W::PointCamera.text(c.locale).to_owned()),
                Spinner::new()
                    .label(W::Scanning.text(c.locale))
                    .reduced_motion(c.reduced)
                    .build(c.t),
            ],
            actions: vec![type_instead(c)],
        },
        Camera::Denied => Step {
            heading,
            body: vec![
                Callout::new(
                    "camera-denied",
                    CalloutTone::Warning,
                    W::CameraOff.text(c.locale),
                    W::TypeShownCode.text(c.locale),
                )
                .size_class(c.size)
                .build(c.t),
                typed(),
            ],
            actions: vec![
                primary(
                    c,
                    ("pair", W::SignIn.text(c.locale)),
                    checking,
                    PhoneState::submit_pairing,
                ),
                back(c, W::Back.text(c.locale)),
            ],
        },
        Camera::Off => Step {
            heading,
            body: vec![words(c, W::OpenDevices.text(c.locale).to_owned()), typed()],
            actions: vec![
                primary(
                    c,
                    ("pair", W::SignIn.text(c.locale)),
                    checking,
                    PhoneState::submit_pairing,
                ),
                button(
                    c,
                    ("scan", W::ScanCode.text(c.locale)),
                    ButtonKind::Secondary,
                    PhoneState::scan_pairing,
                ),
                back(c, W::Back.text(c.locale)),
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
                    ("browser", W::ContinueInBrowser.text(c.locale)),
                    ButtonKind::Primary,
                    |s: &mut PhoneState| s.send(Intent::ChooseBrowser),
                ));
            }
            if *pairing {
                actions.push(button(
                    c,
                    ("pairing", W::UsePairingCode.text(c.locale)),
                    ButtonKind::Secondary,
                    |s: &mut PhoneState| s.send(Intent::ChoosePairing),
                ));
            }
            actions.push(back(c, W::OtherInstance.text(c.locale)));
            Step {
                heading: W::SignInTo.say(c.locale, &[("instance", instance)]),
                body: vec![words(c, W::ChooseHow.text(c.locale).to_owned())],
                actions,
            }
        },
        SignInStage::Browser { instance } => {
            let (heading, body) = waiting(
                c,
                W::FinishInBrowser.text(c.locale),
                W::BrowserBody.say(c.locale, &[("instance", instance)]),
                W::WaitingBrowser.text(c.locale),
            );
            Step {
                heading,
                body,
                actions: vec![
                    button(
                        c,
                        ("browser-again", W::OpenBrowserAgain.text(c.locale)),
                        ButtonKind::Secondary,
                        |s: &mut PhoneState| s.send(Intent::ChooseBrowser),
                    ),
                    back(c, W::Back.text(c.locale)),
                ],
            }
        },
        SignInStage::Restoring { instance } => {
            let (heading, body) = waiting(
                c,
                W::SigningInAgain.text(c.locale),
                W::RestoringBody.say(c.locale, &[("instance", instance)]),
                W::Restoring.text(c.locale),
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
