//! The gate's presses: each sign-in intent becomes the phone's own step
//! (the scanner, the typed code) or an ask of the library's sign-in or
//! session, carried out by the host; and the gate drawn as the shared
//! sign-in view over the shell's state.

use systemprompt_mobile::{SignInPath as LibraryPath, SignInStep};
use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use super::gate::{Gate, stage};
use super::{HostAction, PhoneShell};
use crate::frame::SizeClass;
use crate::signin::{
    Insets, PairingStep, SignInIntent, SignInModel, SignInPath, SignInProblem, SignInStage, sign_in,
};

/// What a press on the gate asks the host to do with the library's
/// sign-in or session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInAsk {
    EnterAddress(String),
    ChoosePath(SignInPath),
    PairingCode(String),
    Back,
    TrustKey { changed: bool },
    SignOut,
    OpenUpdate(String),
}

#[must_use]
pub const fn library_path(path: SignInPath) -> LibraryPath {
    match path {
        SignInPath::Browser => LibraryPath::Browser,
        SignInPath::Passkey => LibraryPath::Passkey,
        SignInPath::Pairing => LibraryPath::PairingCode,
    }
}

// Why: where the update a too-old app is offered can be had, if anywhere.
#[must_use]
pub fn update_location(gate: &Gate) -> Option<String> {
    match gate.sign_in.as_ref().map(|s| &s.step) {
        Some(SignInStep::BelowMinimumVersion {
            update: Some(offer),
            ..
        }) => Some(offer.location.clone()),
        _ => None,
    }
}

fn field(shell: &mut PhoneShell) -> &mut TextEdit {
    &mut shell.gate.field
}

fn ask(shell: &mut PhoneShell, request: SignInAsk) {
    shell.ask(HostAction::SignIn(request));
}

// Why: the gate for `stage`, drawn as the shared sign-in view.
pub fn gate(
    t: &Tokens,
    shell: &PhoneShell,
    stage: SignInStage,
    insets: Insets,
    size: SizeClass,
) -> El {
    let model = SignInModel {
        stage,
        address: &shell.gate.field,
        default_instance: shell
            .gate
            .sign_in
            .as_ref()
            .and_then(|s| s.default_instance.as_deref()),
        known: &[],
        insets,
    };
    sign_in(t, &model, field, size, send)
}

// Why: a failure at an address tries that address again; a failed first
// sync syncs again; anything else steps back to where it can be retried.
fn retry(shell: &mut PhoneShell, current: Option<SignInStage>) {
    match current {
        Some(SignInStage::Sync { .. }) => shell.ask(HostAction::Fix(Fix::SyncNow)),
        Some(SignInStage::Problem(
            SignInProblem::Unreachable { address } | SignInProblem::CertificateRefused { address },
        )) => ask(shell, SignInAsk::EnterAddress(address)),
        Some(SignInStage::Problem(SignInProblem::CleartextRefused { .. })) => {
            shell.gate.refused = None;
        },
        _ => ask(shell, SignInAsk::Back),
    }
}

pub fn send(shell: &mut PhoneShell, intent: SignInIntent) {
    let current = stage(&shell.gate);
    match intent {
        SignInIntent::SubmitAddress => {
            let typed = match &current {
                Some(SignInStage::Managed { address, .. }) => address.clone(),
                _ => shell.gate.field.text.trim().to_owned(),
            };
            shell.gate.refused = None;
            ask(shell, SignInAsk::EnterAddress(typed));
        },
        SignInIntent::ChooseBrowser | SignInIntent::OpenBrowser => {
            ask(shell, SignInAsk::ChoosePath(SignInPath::Browser));
        },
        SignInIntent::ChoosePasskey => ask(shell, SignInAsk::ChoosePath(SignInPath::Passkey)),
        SignInIntent::ChoosePairing => {
            shell.gate.pairing = PairingStep::Rationale;
            ask(shell, SignInAsk::ChoosePath(SignInPath::Pairing));
        },
        SignInIntent::ScanCode => {
            shell.gate.pairing = PairingStep::Scanning;
            shell.ask(HostAction::ScanPairingCode);
        },
        SignInIntent::TypeCode => {
            shell.gate.pairing = PairingStep::Typing;
            shell.gate.field = TextEdit::default();
        },
        SignInIntent::SubmitCode => {
            let code = shell.gate.field.text.trim().to_owned();
            if !code.is_empty() {
                shell.gate.pairing = PairingStep::Checking;
                ask(shell, SignInAsk::PairingCode(code));
            }
        },
        // Why: a refused plain-HTTP address never left the address step, so
        // going back only clears it.
        SignInIntent::Back if shell.gate.refused.is_some() => shell.gate.refused = None,
        SignInIntent::Back => {
            shell.gate.pairing = PairingStep::Rationale;
            ask(shell, SignInAsk::Back);
        },
        SignInIntent::Retry => retry(shell, current),
        SignInIntent::TrustKey => {
            let changed = matches!(
                current,
                Some(SignInStage::KeyTrust {
                    pinned: Some(_),
                    ..
                })
            );
            ask(shell, SignInAsk::TrustKey { changed });
        },
        SignInIntent::SignOut => ask(shell, SignInAsk::SignOut),
        SignInIntent::OpenUpdate => {
            if let Some(location) = update_location(&shell.gate) {
                ask(shell, SignInAsk::OpenUpdate(location));
            }
        },
        // Why: the phone has no welcome step, keeps no list of instances,
        // shows no device code and moves past a sign-in by itself.
        SignInIntent::Begin
        | SignInIntent::ChooseInstance(_)
        | SignInIntent::CopyCode
        | SignInIntent::Continue => {},
    }
}

// Why: the camera's scan ended: with a code it is checked at once; without one
// the person is back at the camera's step.
pub fn scanned(shell: &mut PhoneShell, code: Option<String>) {
    match code.map(|c| c.trim().to_owned()).filter(|c| !c.is_empty()) {
        Some(code) => {
            shell.gate.pairing = PairingStep::Checking;
            shell.gate.field = TextEdit::new(&code);
            ask(shell, SignInAsk::PairingCode(code));
        },
        None if shell.gate.pairing == PairingStep::Scanning => {
            shell.gate.pairing = PairingStep::Rationale;
        },
        None => {},
    }
}

// Why: the system refused the camera, so the code can only be typed.
pub fn camera_refused(shell: &mut PhoneShell) {
    shell.gate.pairing = PairingStep::Denied;
}

// Why: the library refused `address` before connecting (plain HTTP).
pub fn cleartext_refused(shell: &mut PhoneShell, address: String) {
    shell.gate.refused = Some(address);
}
