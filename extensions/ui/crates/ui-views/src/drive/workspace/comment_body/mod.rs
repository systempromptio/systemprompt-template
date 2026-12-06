//! A comment's body as a small, safe Markdown subset: paragraphs, bullet
//! and numbered lists, fenced code, inline bold, italic and code, https
//! links and `@[Name](user:id)` mentions drawn as chips with the person's
//! current name. Nothing is ever read as markup: every other character,
//! HTML included, is drawn as the text it is. The composer's note says who
//! a mention will share the document with, or why Post is held.

mod draw;
mod inline;
mod note;
mod parse;
mod scan;
mod words;

pub use draw::{MAX_LABEL, comment_body, mention_name, plain_text};
pub use inline::{Inline, MAX_DEPTH, parse_inline};
pub(crate) use note::note_view;
pub use note::{ComposerNote, composer_note, unshared_mentions};
pub use parse::{Block, parse_body};
pub use scan::https_href;
