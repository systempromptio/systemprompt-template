//! [`RoutinesEngine`]: the scheduled-task tools, each waiting on the proposal desk.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::engine::run::extension::{EngineExtension, ExtensionMetadata, ExtensionTool};
use systemprompt::routines::proposals::{ProposalDesk, routine_tools};

use super::RoutinesExtension;

pub const PERMISSION: &str = "routines";

/// What routines add to sessions: the scheduled-task tools, which ask the
/// person on a card themselves.
#[derive(Debug, Clone)]
pub struct RoutinesEngine {
    desk: ProposalDesk,
}

impl RoutinesEngine {
    pub const fn new(desk: ProposalDesk) -> Self {
        Self { desk }
    }
}

impl EngineExtension for RoutinesEngine {
    fn metadata(&self) -> ExtensionMetadata {
        RoutinesExtension::describe()
    }

    fn tools(&self) -> Vec<ExtensionTool> {
        routine_tools(&self.desk)
            .into_iter()
            .map(|tool| ExtensionTool::asking_itself(tool, PERMISSION))
            .collect()
    }
}
