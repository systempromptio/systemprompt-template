//! The composer: a floating notched surface docked at the bottom of the
//! reading column, above the keyboard and the safe area, holding the draft,
//! its attachments, the model and the one filled send action. In an empty
//! session it sits centred under a greeting and flies to the dock on the
//! first send as a single matched flight.

mod bindings;
mod chips;
mod dock;
mod empty;
mod input;
mod state;
mod strings;

pub use bindings::composer_bindings;
pub use dock::{COMPOSER_KEY, COMPOSER_MATCH, Placement, composer};
pub use empty::empty_session;
pub use input::INPUT_KEY;
pub use state::{ComposerState, SendPhase, attachment_name};

use crate::transcript::RowRef;

/// What a press or key in the composer asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposerIntent {
    Send,
    Stop,
    EditLast,
    Attach,
    RemoveAttachment(RowRef),
    PickModel,
    UseSuggestion(RowRef),
}

/// How the composer hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ComposerIntent);

/// The host's lens onto its composer state and its intent handler.
pub struct ComposerHost<S> {
    pub state: fn(&mut S) -> &mut ComposerState,
    pub send: Dispatch<S>,
}

impl<S> Clone for ComposerHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ComposerHost<S> {}
