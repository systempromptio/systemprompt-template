//! The composer: a floating surface docked at the bottom of the reading
//! column, above the keyboard and the safe area, holding the draft, its
//! attachments, the model and the one filled send action. In an empty
//! session it sits centred under a greeting and is docked from the first
//! send. On a desktop the empty session sets it under a faint wordmark
//! over a slow ambient wash, with a quiet row of context under it.

mod ambient;
mod bindings;
mod chips;
mod context;
mod dock;
mod empty;
mod extras;
mod input;
mod state;
mod strings;

pub use bindings::composer_bindings;
pub use chips::MODEL_CHIP_KEY;
pub use dock::{COMPOSER_KEY, COMPOSER_SURFACE_KEY, Placement, composer, composer_with};
pub use ambient::WASH_KEY;
pub use empty::{EmptyParts, empty_session, empty_session_with};
pub use extras::{ComposerExtras, Dictating, Upload, UploadPhase};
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
    Dictate,
}

/// How the composer hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, ComposerIntent);

/// Which of the composer's optional controls the host wires. A control
/// left out is not drawn, takes no space and is not a tab stop, and its key
/// does nothing. Suggestions are left out by passing none to
/// [`empty_session`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposerOffers {
    pub attach: bool,
    pub edit_last: bool,
}

impl ComposerOffers {
    pub const ALL: Self = Self {
        attach: true,
        edit_last: true,
    };

    // Why: the host filters its palette and key table with this, so a
    // left-out control's command goes with it.
    #[must_use]
    pub const fn admits(&self, intent: &ComposerIntent) -> bool {
        match intent {
            ComposerIntent::Attach | ComposerIntent::RemoveAttachment(_) => self.attach,
            ComposerIntent::EditLast => self.edit_last,
            _ => true,
        }
    }
}

impl Default for ComposerOffers {
    fn default() -> Self {
        Self::ALL
    }
}

/// The host's lens onto its composer state, its intent handler, and the
/// optional controls it wires.
pub struct ComposerHost<S> {
    pub state: fn(&mut S) -> &mut ComposerState,
    pub send: Dispatch<S>,
    pub offers: ComposerOffers,
}

impl<S> Clone for ComposerHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ComposerHost<S> {}
