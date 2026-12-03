//! Glyphs the kit's set lacks, drawn on its 16 pt grid with a 1 pt stroke in
//! `currentColor`, so they sit beside `rune_kit::glyphs` and take the same icon
//! colours.
//!
//! Each is named for the thing it draws, not for a screen. Where the kit has
//! a glyph (CLOSE, CHECK, SEARCH and the rest of `rune_kit::glyphs`), use it.

mod base;
mod document;
mod text;

pub use base::*;
pub use document::*;
pub use text::*;
