//! The block editor, a kit component for long documents.
//!
//! A document of blocks (paragraphs, headings, lists, todos, quotes, code,
//! table rows and atoms) with marked inline text, drawn in Rune virtual rows
//! so a 50-page document stays inside the frame budget. The caret's cell is
//! one real Rune text field (input methods work with no host hook); every
//! other block is selectable rich text. The editor reads a
//! `DocumentSource`, never writes it: each edit comes out as a typed
//! `EditOp` the source applies, and undo lives in the model.

mod commands;
mod keys;
mod margin;
mod model;
mod peers;
mod pointer;
mod runs;
mod source;
mod state;
mod still;
mod strings;
mod view;

pub use commands::EditCommand;
pub use margin::{editor_view, editor_view_margin, editor_view_peers, editor_view_with};
pub use model::{
    BlockKey, BlockKind, CaretMove, ClipFragment, DocPos, EditBlock, EditDoc, EditMark, EditOp,
    Inline, MarkKind, MarkSpan, fragment_html,
};
pub use peers::PeerMark;
pub use source::{DocumentSource, SourceChange};
pub use state::BlockEditor;
pub use view::EditorLens;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests_budget;
#[cfg(test)]
mod tests_input;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_margin;
#[cfg(test)]
mod tests_model;
#[cfg(test)]
mod tests_peers;
#[cfg(test)]
mod tests_rules;
#[cfg(test)]
mod tests_source;
