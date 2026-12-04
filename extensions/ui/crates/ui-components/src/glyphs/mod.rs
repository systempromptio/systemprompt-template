//! Glyphs the kit's set lacks, drawn on its 16 pt grid with a 1 pt stroke in
//! `currentColor`, so they sit beside `rune_kit::glyphs` and take the same icon
//! colours.
//!
//! Each is named for the thing it draws, not for a screen. Where the kit has
//! a glyph (CLOSE, CHECK, SEARCH and the rest of `rune_kit::glyphs`), use it.

mod act;
mod base;
mod document;
#[cfg(test)]
mod tests;
mod text;

pub use act::{ARCHIVE, PAUSE, PENCIL, SHARE, TRASH};
pub use base::{
    AGENT, ARROW_LEFT, ARROW_UP, CHAT, CHEVRON_LEFT, CLOCK, FOLDER_PLUS, GEAR, GIT_BRANCH, GLOBE,
    GRID, INBOX, INSTANCE, MENU, MONITOR, MORE, PEOPLE, PHONE, REFRESH, SCALES, SHIELD_CHECK,
    TERMINAL, TRIANGLE_ALERT, UPDATE,
};
pub use document::{
    DECK, DETAILS, DOWNLOAD, HOME, OUTLINE, PDF, PRESENT, SHEET, SIDE_PANEL, SORT, UPLOAD,
    VIEW_GRID, VIEW_LIST,
};
pub use text::{
    BOLD, CLEAR_FORMAT, CODE, COMMENT, DIVIDER, INDENT, ITALIC, LINK, LIST_BULLETS, LIST_NUMBERS,
    OUTDENT, PAGE_BREAK, REDO, STRIKE, TABLE, TEXT_STYLE, UNDERLINE, UNDO,
};
