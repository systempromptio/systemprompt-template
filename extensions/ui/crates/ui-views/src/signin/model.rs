//! What the sign-in flow shows, reduced from core's sign-in machine
//! (`SignInState`: its step, its phase and the instance it found). The
//! reduction is total: every core step and fault lands on one stage, and a
//! fault the person cannot act on lands on `Unexpected` with a way back.

use systemprompt_harness::client::core::Phase;
use systemprompt_harness::client::sign_in::{SignInFault, SignInState, SignInStep};
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// What the window reserves at its bottom edge: the on-screen keyboard and
/// the system's safe area, both in points. Sign-in sits outside the frame,
/// so it lifts its own surface clear of them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Insets {
    pub keyboard: f32,
    pub safe_bottom: f32,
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

/// Everything the flow draws from: the stage, the address field the host
/// owns, the brand's default instance if it has one, the instances it
/// knows and the insets the primary action clears.
pub struct SignInModel<'a> {
    pub stage: SignInStage,
    pub address: &'a TextEdit,
    pub default_instance: Option<&'a str>,
    pub known: &'a [KnownInstance],
    pub insets: Insets,
}

fn instance_name(state: &SignInState) -> String {
    state
        .instance
        .as_ref()
        .map(|facts| {
            facts
                .display_name
                .clone()
                .unwrap_or_else(|| facts.address.clone())
        })
        .unwrap_or_default()
}

fn address(state: &SignInState) -> String {
    match &state.step {
        SignInStep::Discovering { address } => address.clone(),
        _ => state
            .instance
            .as_ref()
            .map(|facts| facts.address.clone())
            .unwrap_or_default(),
    }
}

fn fault(state: &SignInState, fault: &SignInFault) -> SignInStage {
    let problem = match fault {
        SignInFault::UnusableAddress => {
            return SignInStage::Instance {
                checking: false,
                problem: Some(AddressProblem::Empty),
            };
        },
        SignInFault::NotAnInstance | SignInFault::ForeignRedirect => {
            return SignInStage::Instance {
                checking: false,
                problem: Some(AddressProblem::NotAnInstance),
            };
        },
        SignInFault::Unreachable | SignInFault::Certificate(_) => SignInProblem::Unreachable {
            address: address(state),
        },
        SignInFault::Refused | SignInFault::CodeRejected | SignInFault::Locked { .. } => {
            SignInProblem::Refused
        },
        SignInFault::CodeExpired | SignInFault::OutOfStep => SignInProblem::CodeExpired,
        SignInFault::Incompatible => SignInProblem::Incompatible,
        SignInFault::RateLimited { .. } => SignInProblem::RateLimited,
        SignInFault::HarnessHostWithheld => SignInProblem::NoHarnessHost,
        SignInFault::HarnessNotEnabledForUser => SignInProblem::NotEnabled,
        SignInFault::Passkey(_) | SignInFault::Vault(_) | SignInFault::NothingKept => {
            SignInProblem::Unexpected
        },
    };
    SignInStage::Problem(problem)
}

// Why: core has no device-code step to show (its pairing step waits for a
// code typed in); the code slot stays empty until it publishes one.
#[must_use]
pub fn stage_from(state: &SignInState, online: bool) -> SignInStage {
    if !online {
        return SignInStage::Problem(SignInProblem::Offline);
    }
    if let Phase::Error(f) = &state.phase {
        return fault(state, f);
    }
    let instance = instance_name(state);
    match &state.step {
        SignInStep::EnterAddress => SignInStage::Instance {
            checking: false,
            problem: None,
        },
        SignInStep::Discovering { .. } => SignInStage::Instance {
            checking: true,
            problem: None,
        },
        SignInStep::BelowMinimumVersion { .. } => SignInStage::Problem(SignInProblem::Incompatible),
        SignInStep::Options { .. } => SignInStage::Browser {
            instance,
            waiting: false,
            code: None,
        },
        SignInStep::Browser { .. }
        | SignInStep::Passkey { .. }
        | SignInStep::Pairing
        | SignInStep::Exchanging { .. } => SignInStage::Browser {
            instance,
            waiting: true,
            code: None,
        },
        SignInStep::SignedIn => SignInStage::Success { instance },
    }
}
