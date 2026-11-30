//! Sign-in as one continuous flow in a single centred notched surface:
//! welcome with the brand mark, the instance to sign in to, the browser
//! step with a calm progress line (and the code for a device flow, with
//! copy), success, and each failure with its cause and next step. Steps
//! slide horizontally inside the surface while the mark and the surface stay
//! put; on success the mark flies to the sidebar head as one matched flight.
//! At Compact the flow is a full page with its primary action above the
//! keyboard.

mod bindings;
mod browser;
mod model;
mod steps;
mod strings;
mod view;

pub use bindings::signin_bindings;
pub use model::{
    AddressProblem, Insets, KnownInstance, SignInModel, SignInProblem, SignInStage, stage_from,
};
pub use view::{BRAND_MATCH, SIGNIN_KEY, STEP_HEADING, sign_in};
pub(crate) use view::{flight, long_travel};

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
}

/// How the flow hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, SignInIntent);
