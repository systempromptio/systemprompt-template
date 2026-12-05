//! [`WorkEngine`]: the "Working on" prompt section of a bound session.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::engine::run::extension::{
    EngineExtension, ExtensionMetadata, PromptContext, PromptSection,
};

use super::WorkExtension;
use super::bindings::WorkBindings;
use super::render::work_section;

/// Adds one section to each step of a session bound to a subject, and none
/// to any other.
#[derive(Debug, Clone)]
pub struct WorkEngine {
    bindings: WorkBindings,
}

impl WorkEngine {
    #[must_use]
    pub const fn new(bindings: WorkBindings) -> Self {
        Self { bindings }
    }
}

impl EngineExtension for WorkEngine {
    fn metadata(&self) -> ExtensionMetadata {
        WorkExtension::describe()
    }

    fn prompt_sections(&self, step: &PromptContext<'_>) -> Vec<PromptSection> {
        self.bindings
            .get(step.session_id)
            .map(|work| work_section(&work))
            .into_iter()
            .collect()
    }
}
