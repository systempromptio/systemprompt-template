//! Sign-in as one flow in a single centred card: welcome with the brand
//! mark, the instance to sign in to, the browser step with a calm progress
//! line (and the code for a device flow, with copy), success, and each
//! failure with its cause and next step. Steps change in place at once.
//! At Compact the flow is a full page with its primary action above the
//! keyboard.

mod bindings;
mod browser;
mod hold;
mod model;
mod paths;
mod stages;
mod steps;
mod strings;
mod view;

pub use bindings::signin_bindings;
pub use model::{
    AddressProblem, Insets, KnownInstance, SignInModel, SignInProblem, SignInStage, stage_from,
};
pub use stages::{PairingFault, PairingStep, SignInPath, SignOutNotice, SyncCause, SyncHold};
pub use view::{SIGNIN_KEY, STEP_HEADING, sign_in};

use crate::transcript::RowRef;

/// What a press or a key in the sign-in flow asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInIntent {
    Begin,
    SubmitAddress,
    ChooseInstance(RowRef),
    OpenBrowser,
    CopyCode,
    Back,
    Retry,
    Continue,
    ChooseBrowser,
    ChoosePasskey,
    ChoosePairing,
    ScanCode,
    TypeCode,
    SubmitCode,
    TrustKey,
    SignOut,
    OpenUpdate,
}

/// How the flow hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, SignInIntent);
