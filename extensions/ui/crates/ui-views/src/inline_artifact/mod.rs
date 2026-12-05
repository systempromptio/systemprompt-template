//! An artifact drawn inline in the chat transcript.
//!
//! A card with its title,
//! kind and version, its body capped and faded until expanded, and the
//! controls to expand it, open it in the work pane and copy a table. A table
//! sorts by a column and filters its rows; a form fills and submits in place.
//! A text, a table or a list is edited in place: a tick, a cell, an item or
//! the markdown, drawn at once while the host writes it; the version in the
//! head opens the versions held, to preview or restore. Metrics, a dashboard
//! of blocks and an image draw read-only.
//!
//! The state is the artifact section's (`systemprompt_ui_sections::artifact`),
//! held in the transcript's state; a press hands the host an
//! [`ArtifactIntent`](systemprompt_ui_sections::artifact::ArtifactIntent).
//! The conversation header carries a count of the chat's artifacts that opens
//! a list of them.

mod actions;
mod block;
mod body;
mod convert;
mod dashboard;
mod edit_list;
mod edit_problem;
mod edit_table;
mod edit_text;
mod form;
mod head;
mod head_kept;
mod host;
mod image;
mod keys;
mod list;
mod live_line;
mod metrics;
mod row_sheet;
mod strings;
mod table;
mod versions;

#[cfg(test)]
mod block_tests;
#[cfg(test)]
mod design_tests;
#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod fixture_tests;
#[cfg(test)]
mod head_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod kinds_tests;
#[cfg(test)]
mod locale_tests;
#[cfg(test)]
mod versions_tests;

use block::look_key;
pub use block::{cap, inline_artifact};
pub(crate) use block::{edits_version, row_block};
pub use host::{ArtifactEdits, InlineHost, Lens, Route};
pub use keys::{
    ARTIFACTS_COUNT_KEY, ARTIFACTS_LIST_KEY, INLINE_KEY, block_cell_key, block_key, cell_key,
    field_key, input_key, item_key, kept_key, list_row_key, part_key, preview_key, remove_item_key,
    remove_row_key, restore_key, row_edit_key, sort_key, tick_key, version_base, version_row_key,
};
pub use list::artifacts_count;
