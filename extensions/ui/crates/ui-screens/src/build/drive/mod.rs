//! The Drive screen's model.
//!
//! What is browsed, the folder tree as rows, the preview text built from a
//! document's outline, links into the instance and the local folder, what the
//! screen is pointed at, which folder the sync uses, and why a call failed.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod browse;
mod folders;
mod items;
mod links;
mod preview_text;
mod sync_folder;
mod target;

pub use browse::{Browse, BrowseScope, DriveLoad, SortKey, sort_documents};
pub use folders::{FolderRow, folder_rows};
pub use items::{CommentThread, DriveFailure, FolderNode, comment_threads, folder_tree};
pub use links::{local_path, web_link};
pub use preview_text::{AnchorChoice, EXCERPT_CHARS, PREVIEW_LIMIT, PreviewText};
pub use sync_folder::{SyncFolder, default_folder};
pub use target::DriveTarget;
