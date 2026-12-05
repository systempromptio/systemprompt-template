//! An artifact drawn inline in the chat transcript: a card with its title,
//! kind and version, its body capped and faded until expanded, and the
//! controls to expand it, open it in the work pane and copy a table. A table
//! sorts by a column and filters its rows; a form fills and submits in place.
//!
//! The state is the artifact section's (`systemprompt_ui_sections::artifact`),
//! held in the transcript's state; a press hands the host an
//! [`ArtifactIntent`](systemprompt_ui_sections::artifact::ArtifactIntent).
//! The conversation header carries a count of the chat's artifacts that opens
//! a list of them.

mod block;
mod convert;
mod form;
mod head;
mod host;
mod keys;
mod list;
mod strings;
mod table;

#[cfg(test)]
mod block_tests;
#[cfg(test)]
mod fixture_tests;
#[cfg(test)]
mod head_tests;
#[cfg(test)]
mod locale_tests;

use block::look_key;
pub use block::{cap, inline_artifact};
pub(crate) use block::{edits_version, row_block};
pub use host::{ArtifactEdits, InlineHost, Lens, Route};
pub use keys::*;
pub use list::artifacts_count;
