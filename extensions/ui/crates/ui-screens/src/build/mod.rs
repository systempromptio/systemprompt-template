//! The screen models built from state core publishes.
//!
//! The sidebar and the session header from the engine store's sessions and
//! run status, the composer's routing, the transcript's order-keeping edits,
//! the Drive screen, the permission settings page and the extension
//! destinations' admission. Nothing here holds a toolkit handle, spawns or
//! awaits.

pub mod composer;
pub mod destinations;
pub mod drive;
pub mod session_header;
pub mod settings;
pub mod sidebar;
pub mod transcript;
