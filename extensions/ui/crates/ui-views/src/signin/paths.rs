//! The steps before a credential exists on the phone: the instance a
//! managed device is locked to, the ways the instance offers to sign in
//! (with why the person is back here, after a sign-out), and the pairing
//! code, scanned by the camera or typed.

use super::strings::{HoldWords as H, SignInWords as W};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, fit};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col};
use systemprompt_ui_components::typography;

use super::steps::{Step, StepCx, button, words};
use super::{
    PairingFault, PairingStep, SignInIntent, SignInModel, SignInPath, SignOutNotice, strings,
};
use crate::governance::touch_height;

fn busy_primary<S: 'static>(
    c: StepCx<'_, S>,
    key: &str,
    label: &str,
    busy: bool,
    intent: SignInIntent,
) -> El {
    let (t, size, send) = (c.t, c.size, c.send);
    fit(
        size,
        ButtonProps::new(key.to_owned(), label.to_owned())
            .kind(ButtonKind::Primary)
            .busy(busy)
            .disabled(busy)
            .view(t, move |state: &mut S| send(state, intent.clone()))
            .min_h(touch_height(t, size)),
    )
}

pub(super) fn managed<S: 'static>(c: StepCx<'_, S>, address: &str, checking: bool) -> Step {
    let (t, size) = (c.t, c.size);
    Step {
        heading: H::Managed.text(c.locale).to_owned(),
        body: vec![
            words(t, size, "step-body", H::ManagedBody.text(c.locale)),
            typography::meta(t, size, address.to_owned())
                .key("managed-address")
                .wrap()
                .w_full(),
        ],
        actions: vec![busy_primary(
            c,
            "submit-address",
            if checking {
                W::Checking.text(c.locale)
            } else {
                W::Continue.text(c.locale)
            },
            checking,
            SignInIntent::SubmitAddress,
        )],
    }
}

fn path_button(locale: Locale, path: SignInPath) -> (&'static str, &'static str, SignInIntent) {
    match path {
        SignInPath::Browser => (
            "open-browser",
            W::OpenBrowser.text(locale),
            SignInIntent::ChooseBrowser,
        ),
        SignInPath::Passkey => (
            "passkey",
            H::Passkey.text(locale),
            SignInIntent::ChoosePasskey,
        ),
        SignInPath::Pairing => (
            "pairing",
            H::Pairing.text(locale),
            SignInIntent::ChoosePairing,
        ),
    }
}

// Why: the notice is one line above the choices, so the person knows why
// they are signing in again without a heavy banner (N4).
fn notice<S>(c: StepCx<'_, S>, notice: SignOutNotice) -> El {
    let words = match notice {
        SignOutNotice::SignedOut => H::SignedOut.text(c.locale),
        SignOutNotice::CredentialRefused => H::CredentialRefused.text(c.locale),
    };
    InlineNotice::new("signed-out", words)
        .size_class(c.size)
        .build(c.t)
        .live_region(LiveRegion::Polite)
}

pub(super) fn options<S: 'static>(
    c: StepCx<'_, S>,
    instance: &str,
    paths: &[SignInPath],
    signed_out: Option<SignOutNotice>,
) -> Step {
    let (t, size) = (c.t, c.size);
    let mut body: Vec<El> = signed_out.map(|n| notice(c, n)).into_iter().collect();
    body.push(words(t, size, "step-body", H::OptionsBody.text(c.locale)));
    let mut actions: Vec<El> = paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let (key, label, intent) = path_button(c.locale, *path);
            let kind = if i == 0 {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            button(c, key, label, kind, intent)
        })
        .collect();
    actions.push(button(
        c,
        "other-instance",
        W::Other.text(c.locale),
        ButtonKind::Ghost,
        SignInIntent::Back,
    ));
    Step {
        heading: strings::say(c.locale, H::Options, "instance", instance),
        body,
        actions,
    }
}

fn code_field<S: 'static>(
    c: StepCx<'_, S>,
    model: &SignInModel<'_>,
    field: fn(&mut S) -> &mut TextEdit,
    checking: bool,
    fault: Option<PairingFault>,
) -> El {
    TextFieldProps::new("pairing-code", H::CodeField.text(c.locale))
        .hint(H::CodeHint.text(c.locale))
        .error(fault.map(|fault| strings::pairing_fault(c.locale, fault)))
        .disabled(checking)
        .view(c.t, model.address, field)
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn pairing<S: 'static>(
    c: StepCx<'_, S>,
    model: &SignInModel<'_>,
    field: fn(&mut S) -> &mut TextEdit,
    step: PairingStep,
    fault: Option<PairingFault>,
) -> Step {
    let (t, size) = (c.t, c.size);
    let back = || {
        button(
            c,
            "back",
            W::Back.text(c.locale),
            ButtonKind::Ghost,
            SignInIntent::Back,
        )
    };
    let (body, actions) = match step {
        PairingStep::Rationale => (
            vec![words(t, size, "step-body", H::CameraBody.text(c.locale))],
            vec![
                button(
                    c,
                    "scan",
                    H::Scan.text(c.locale),
                    ButtonKind::Primary,
                    SignInIntent::ScanCode,
                ),
                button(
                    c,
                    "type-code",
                    H::TypeCode.text(c.locale),
                    ButtonKind::Secondary,
                    SignInIntent::TypeCode,
                ),
                back(),
            ],
        ),
        PairingStep::Denied => (
            vec![
                Callout::new(
                    "camera-denied",
                    CalloutTone::Warning,
                    H::CameraDenied.text(c.locale),
                    strings::sentence(c.locale, H::CameraDeniedCause.text(c.locale)),
                )
                .next_step(H::CameraDeniedNext.text(c.locale))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
            ],
            vec![
                button(
                    c,
                    "type-code",
                    H::TypeCode.text(c.locale),
                    ButtonKind::Primary,
                    SignInIntent::TypeCode,
                ),
                button(
                    c,
                    "scan",
                    H::ScanAgain.text(c.locale),
                    ButtonKind::Secondary,
                    SignInIntent::ScanCode,
                ),
                back(),
            ],
        ),
        PairingStep::Scanning => (
            vec![
                col()
                    .key("scanning")
                    .role("status")
                    .label(H::Scanning.text(c.locale))
                    .live_region(LiveRegion::Polite)
                    .w_full()
                    .gap(t.layout.space.xs)
                    .child(words(
                        t,
                        size,
                        "scanning-body",
                        H::ScanningBody.text(c.locale),
                    ))
                    .child(
                        ProgressBar::new("scanning-progress")
                            .label(H::Scanning.text(c.locale))
                            .build(t),
                    ),
            ],
            vec![
                button(
                    c,
                    "type-code",
                    H::TypeCode.text(c.locale),
                    ButtonKind::Secondary,
                    SignInIntent::TypeCode,
                ),
                back(),
            ],
        ),
        PairingStep::Typing | PairingStep::Checking => {
            let checking = step == PairingStep::Checking;
            (
                vec![code_field(c, model, field, checking, fault)],
                vec![
                    busy_primary(
                        c,
                        "submit-code",
                        if checking {
                            H::CheckingCode.text(c.locale)
                        } else {
                            H::CheckCode.text(c.locale)
                        },
                        checking,
                        SignInIntent::SubmitCode,
                    ),
                    button(
                        c,
                        "scan",
                        H::Scan.text(c.locale),
                        ButtonKind::Secondary,
                        SignInIntent::ScanCode,
                    ),
                    back(),
                ],
            )
        },
    };
    Step {
        heading: H::PairingTitle.text(c.locale).to_owned(),
        body,
        actions,
    }
}
