//! Sign-in as one flow: on a desktop the signed-out splash (the brand panel
//! beside the step's column), on a phone a single page.
//!
//! Welcome, the instance to sign in to, the browser step with a calm progress
//! line (and the code for a device flow, with copy), success, and each failure
//! with its cause and next step, then the instance this workspace works with
//! and the first sync's progress. A browser wait can be cancelled, which
//! drops its answer. Steps change in place at once. At Compact the flow is a
//! full page with its primary action above the keyboard.

mod bindings;
mod brand;
mod browser;
mod choose;
mod hold;
#[cfg(test)]
mod locale_tests;
mod model;
mod paths;
mod problem;
mod splash;
mod stages;
mod steps;
mod strings;
mod view;
mod wash;

pub use bindings::{signin_bindings, signin_bindings_in};
pub use model::{
    AddressProblem, Insets, KnownInstance, SignInModel, SignInProblem, SignInStage, stage_from,
};
pub use splash::COLUMN_KEY;
pub use stages::{
    ChoosableInstance, PairingFault, PairingStep, SignInPath, SignOutNotice, SyncCause, SyncHold,
};
pub use view::{SIGNIN_KEY, STEP_HEADING, sign_in};
pub use wash::{AMBIENT_WASH_KEY, STILL_WASH_KEY};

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
    Cancel,
    Finish,
}

/// How the flow hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, SignInIntent);
