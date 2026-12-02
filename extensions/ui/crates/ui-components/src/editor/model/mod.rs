//! The editor's document model, with no view and no runtime.
//!
//! Blocks of marked text (`doc`, `inline`, `kind`), the typed operations
//! it emits and undoes (`ops`, `history`), and the edits, formatting, table
//! work, motion, input rules, clipboard and field sync built on them.

mod clip;
mod clip_html;
mod delete;
mod doc;
mod edit;
mod format;
mod history;
mod inline;
mod kind;
mod motion;
mod ops;
mod rules;
mod sync;
mod table;

pub use clip::ClipFragment;
pub use clip_html::fragment_html;
pub use doc::{DocPos, EditBlock, EditDoc};
pub use inline::{EditMark, Inline, MarkKind, MarkSpan};
pub use kind::{BlockKey, BlockKind};
pub use motion::CaretMove;
pub use ops::EditOp;

#[cfg(test)]
pub(crate) use rules::{block_rule, link_rule, mark_rule};
