//! The Drive's engine half: the agent tools, offered only while the instance
//! enables the Drive, completed from the session's working-pane binding.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_engine::run::extension::{EngineExtension, ExtensionMetadata, ExtensionTool};

use super::DriveExtension;
use super::handle::DriveHandle;
use super::tools::{PERMISSION, drive_tools};
use crate::members::work::WorkBindings;

/// What the Drive adds to sessions.
///
/// Search, list, read, propose an edit, create, comment, trash, rename and
/// move, each asking the permission gate itself under [`PERMISSION`]. A
/// proposed edit defaults to the document the session is bound to in `work`.
#[derive(Debug, Clone)]
pub struct DriveEngine {
    handle: DriveHandle,
    work: WorkBindings,
}

impl DriveEngine {
    pub const fn new(handle: DriveHandle, work: WorkBindings) -> Self {
        Self { handle, work }
    }
}

impl EngineExtension for DriveEngine {
    fn metadata(&self) -> ExtensionMetadata {
        DriveExtension::describe()
    }

    fn tools(&self) -> Vec<ExtensionTool> {
        drive_tools(&self.handle, &self.work)
            .into_iter()
            .map(|tool| ExtensionTool::asking_itself(tool, PERMISSION))
            .collect()
    }
}
