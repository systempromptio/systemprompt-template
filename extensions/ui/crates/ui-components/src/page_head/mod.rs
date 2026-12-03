//! The single top bar of a document workspace.
//!
//! `WorkspaceBar` stays one row at every width: back, the document's name
//! (opening a menu), a format badge, a save state, then presence faces, icon
//! actions and one primary button; below Regular the badge and status drop
//! and the icon actions fold into a More menu. A destination page's header
//! is `page::Page`.

mod actions;
mod bar;
mod parts;
mod strings;

pub use bar::WorkspaceBar;
pub use parts::BarParts;
pub use strings::PageHeadWords;
