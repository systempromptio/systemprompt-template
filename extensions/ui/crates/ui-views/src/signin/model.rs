//! What the sign-in flow shows, reduced from the sign-in view the host
//! takes from core's machine (`SignInState::view()`: its step, its phase
//! and the instance it found). The
//! reduction is total: every core step and fault lands on one stage, and a
//! fault the person cannot act on lands on `Unexpected` with a way back.

use systemprompt_models::session::phase::Phase;
use systemprompt_screens::sign_in::{SignInFaultKind, SignInStepKind, SignInView};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::stages::{
    ChoosableInstance, PairingFault, PairingStep, SignInPath, SignOutNotice, SyncHold,
};
use crate::transcript::RowRef;

/// What the window reserves: at its bottom edge the on-screen keyboard and the
/// system's safe area, and at its top trailing corner the width of the system's
/// caption buttons, all in points.
///
/// Sign-in sits outside the frame, so it lifts its own surface clear of them
/// and draws its own caption. `reduced_motion` holds the splash's wash still.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Insets {
    pub keyboard: f32,
    pub safe_bottom: f32,
    pub caption_trailing: f32,
    pub reduced_motion: bool,
}

/// Why the address the person typed cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressProblem {
    Empty,
    NotAnInstance,
}

/// A failure the flow stops on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInProblem {
    Unreachable { address: String },
    Refused,
    CodeExpired,
    Offline,
    Incompatible,
    RateLimited,
    Insecure,
    NoHarnessHost,
    NotEnabled,
    Unexpected,
    CleartextRefused { address: String },
    CertificateRefused { address: String },
    // Why: the app update stopped before the installer had it; `reason` is
    // the updater's own sentence, which names its next step.
    UpdateFailed { reason: String },
    // Why: the person declined the sign-in on the browser's page.
    Denied,
    // Why: the accounts this device keeps did not load; only trying again
    // helps, so no other instance is offered.
    AccountsUnavailable,
}

/// The step on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInStage {
    Welcome,
    Instance {
        checking: bool,
        problem: Option<AddressProblem>,
    },
    Browser {
        instance: String,
        waiting: bool,
        code: Option<String>,
    },
    Success {
        instance: String,
    },
    Problem(SignInProblem),
    Restoring {
        instance: String,
    },
    Managed {
        address: String,
        checking: bool,
    },
    BelowMinimum {
        running: String,
        floor: String,
        update: bool,
    },
    // Why: the update the instance serves is downloading and being checked;
    // `percent` is `None` until the first bytes arrive.
    Updating {
        percent: Option<u8>,
    },
    Options {
        instance: String,
        paths: Vec<SignInPath>,
        notice: Option<SignOutNotice>,
    },
    Pairing {
        instance: String,
        step: PairingStep,
        fault: Option<PairingFault>,
    },
    KeyTrust {
        instance: String,
        offered: String,
        pinned: Option<String>,
    },
    Sync {
        instance: String,
        hold: SyncHold,
    },
    // Why: after sign-in, the instance this workspace works with, each
    // offered with what it syncs; `selected` is the row Finish takes.
    Choose {
        instances: Vec<ChoosableInstance>,
        selected: Option<RowRef>,
    },
    Finalizing {
        synced: u16,
        total: u16,
    },
}

impl SignInStage {
    // Why: the key of the step's body, so each step is its own subtree and
    // focus and reading order start fresh on a new one.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Instance { .. } => "instance",
            Self::Browser { .. } => "browser",
            Self::Success { .. } => "success",
            Self::Problem(_) => "problem",
            Self::Restoring { .. } => "restoring",
            Self::Managed { .. } => "managed",
            Self::BelowMinimum { .. } => "below-minimum",
            Self::Updating { .. } => "updating",
            Self::Options { .. } => "options",
            Self::Pairing { .. } => "pairing",
            Self::KeyTrust { .. } => "key-trust",
            Self::Sync { .. } => "sync",
            Self::Choose { .. } => "choose",
            Self::Finalizing { .. } => "finalizing",
        }
    }
}

/// An instance this device has signed in to before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownInstance {
    pub id: RowRef,
    pub name: String,
    pub host: String,
}

/// Everything the flow draws from.
///
/// The stage, the address field the host owns, the brand's default instance if
/// it has one, the instances it knows, the insets the primary action clears and
/// the language it speaks.
#[derive(Debug)]
pub struct SignInModel<'a> {
    pub stage: SignInStage,
    pub address: &'a TextEdit,
    pub default_instance: Option<&'a str>,
    pub known: &'a [KnownInstance],
    pub insets: Insets,
    pub locale: Locale,
}

fn instance_name(view: &SignInView) -> String {
    view.instance
        .as_ref()
        .map(|found| found.name().to_owned())
        .unwrap_or_default()
}

fn address(view: &SignInView) -> String {
    match &view.step {
        SignInStepKind::Discovering { address } => address.clone(),
        _ => view
            .instance
            .as_ref()
            .map(|found| found.address.clone())
            .unwrap_or_default(),
    }
}

fn fault(view: &SignInView, fault: &SignInFaultKind) -> SignInStage {
    let problem = match fault {
        SignInFaultKind::UnusableAddress => {
            return SignInStage::Instance {
                checking: false,
                problem: Some(AddressProblem::Empty),
            };
        },
        SignInFaultKind::NotAnInstance | SignInFaultKind::ForeignRedirect => {
            return SignInStage::Instance {
                checking: false,
                problem: Some(AddressProblem::NotAnInstance),
            };
        },
        SignInFaultKind::Unreachable | SignInFaultKind::Certificate => SignInProblem::Unreachable {
            address: address(view),
        },
        SignInFaultKind::Refused
        | SignInFaultKind::CodeRejected
        | SignInFaultKind::Locked { .. } => SignInProblem::Refused,
        SignInFaultKind::CodeExpired | SignInFaultKind::OutOfStep => SignInProblem::CodeExpired,
        SignInFaultKind::Incompatible => SignInProblem::Incompatible,
        SignInFaultKind::RateLimited { .. } => SignInProblem::RateLimited,
        SignInFaultKind::HostWithheld => SignInProblem::NoHarnessHost,
        SignInFaultKind::HostNotEnabledForUser => SignInProblem::NotEnabled,
        SignInFaultKind::Vault => SignInProblem::Insecure,
        SignInFaultKind::Passkey | SignInFaultKind::NothingKept => SignInProblem::Unexpected,
    };
    SignInStage::Problem(problem)
}

// Why: core has no device-code step to show (its pairing step waits for a
// code typed in); the code slot stays empty until it publishes one.
#[must_use]
pub fn stage_from(view: &SignInView, online: bool) -> SignInStage {
    if !online {
        return SignInStage::Problem(SignInProblem::Offline);
    }
    if let Phase::Error(f) = &view.phase {
        return fault(view, f);
    }
    let instance = instance_name(view);
    match &view.step {
        SignInStepKind::EnterAddress => SignInStage::Instance {
            checking: false,
            problem: None,
        },
        SignInStepKind::Discovering { .. } => SignInStage::Instance {
            checking: true,
            problem: None,
        },
        SignInStepKind::BelowMinimumVersion { .. } => {
            SignInStage::Problem(SignInProblem::Incompatible)
        },
        SignInStepKind::Options { .. } => SignInStage::Browser {
            instance,
            waiting: false,
            code: None,
        },
        SignInStepKind::Browser
        | SignInStepKind::Passkey
        | SignInStepKind::Pairing
        | SignInStepKind::Exchanging { .. } => SignInStage::Browser {
            instance,
            waiting: true,
            code: None,
        },
        SignInStepKind::SignedIn => SignInStage::Success { instance },
        SignInStepKind::Failed { fault: failed, .. } => fault(view, failed),
    }
}
