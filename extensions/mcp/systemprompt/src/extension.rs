//! The `systemprompt_mcp` composition member: contributes the `systemprompt`
//! toolset and the admin report renderer.

use std::sync::Arc;

use systemprompt::extension::artifact_ui::RenderOn;
use systemprompt::extension::prelude::*;
use systemprompt::mcp::contract::UiSlot;
use systemprompt::mcp::host::ToolsetSlot;
use systemprompt::mcp::services::ui_renderer::UiRenderer;

use crate::reports::AdminRenderer;
use crate::server::{TOOLSET_ID, build};

/// The template's MCP member.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystempromptMcpExtension;

impl Extension for SystempromptMcpExtension {
    fn metadata(&self) -> ExtensionMetadata {
        ExtensionMetadata {
            id: "systemprompt_mcp",
            name: "systemprompt MCP toolset",
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    fn contribute(&self, c: &mut Contributions<'_>) -> Result<(), ContributionError> {
        c.slot::<ToolsetSlot>().toolset(TOOLSET_ID, build);
        c.slot::<ToolsetSlot>()
            .toolset(crate::artifacts::TOOLSET_ID, crate::artifacts::build);
        c.slot::<UiSlot>().renderer(
            RenderOn::ApiAndMcpServers,
            |_r: &Resolved<'_>| -> Result<Arc<dyn UiRenderer>, FactoryError> {
                Ok(Arc::new(AdminRenderer))
            },
        );
        Ok(())
    }
}
