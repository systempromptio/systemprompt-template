//! Conversation drawn from its section: the session list, the open
//! transcript and the composer, at Compact and Regular.
//!
//! Views are pure: the section (`systemprompt_ui_sections::conversation`)
//! holds the state and moves it. A press is sent back through
//! [`ConversationHost::send`]; a decision on a call the transcript holds is
//! an Approvals intent, sent through [`ConversationHost::decide`]. What the
//! host withholds ([`systemprompt_ui_sections::conversation::Serves`]) has
//! no control here. Menus, pickers and confirmations are the host's to
//! present (a sheet on a phone) from the same state; their words are in
//! [`strings`].

mod artifact_draw;
mod cards;
pub mod composer;
mod held;
mod lines;
pub mod sessions;
pub mod strings;
pub mod transcript;

use systemprompt_ui_sections::approvals::ApprovalsIntent;
use systemprompt_ui_sections::conversation::ConversationIntent;

pub use artifact_draw::{ArtifactDraw, DrawCard};
pub use composer::{COMPOSER_KEY, ComposerSlots, composer, send_state, suggestions};
pub use sessions::{RowLook, session_list, session_row};
pub use strings::ConversationWords;
pub use transcript::{TRANSCRIPT_KEY, TranscriptLook, transcript_page};

pub use crate::composer::{MotionFrame, SEND_RING_KEY, SEND_TINT_KEY};

/// How a Conversation view hands an intent to the host's state.
pub type Dispatch<P> = fn(&mut P, ConversationIntent);

/// How a press reaches the host: the section's intents, and the Approvals
/// section's for a call the transcript holds.
#[derive(Debug)]
pub struct ConversationHost<P> {
    pub send: Dispatch<P>,
    pub decide: fn(&mut P, ApprovalsIntent),
}

impl<P> Clone for ConversationHost<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for ConversationHost<P> {}
