//! `systemprompt-ui-screens`: the chrome around a session that the desktop and
//! phone views read before they draw.
//!
//! The models (the frame, the sidebar, the session header, the composer's
//! submission, pickers, modes, suggestions, file search, size classes, window
//! restore and the extension destinations) are plain data: ids, enums, counts
//! and instance data, never a sentence and never a toolkit handle. Each
//! declares its screen states through core's
//! `systemprompt::screens::states::ScreenStates`. `build` holds the pure
//! functions that build them from what core publishes: the engine store's
//! sessions and run status, the Drive's documents, the permission rules and
//! the instance's extension offer; it is compiled with the crate's `build`
//! feature, which links the engine and the Drive.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

#[cfg(feature = "build")]
pub mod build;
pub mod composer;
pub mod destinations;
pub mod file_search;
pub mod frame;
pub mod modes;
pub mod pickers;
pub mod session_header;
pub mod sidebar;
pub mod size_class;
pub mod suggestions;
pub mod window_restore;
