//! The `artifacts` toolset: keep a session artifact as a Drive document,
//! propose that it reads its data from one MCP tool, and propose action
//! buttons on it.
//!
//! Every write goes to core's documents routes over HTTP with the caller's
//! own agent-on-behalf bearer, so it is attributed to the agent acting for
//! the signed-in person and every document rule applies as it would to them.
//! The agent only proposes: a binding or an action is written with the
//! artifact marked undeclared, and the person's own session declares the
//! live-page manifest the first time they open it. Nothing here calls the
//! live-page routes, which refuse agents.

mod actions;
mod bind;
mod drive;
mod keep;
mod policy;
mod source;
mod tools;

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use rmcp::ErrorData as McpError;
use rmcp::model::{CallToolResult, ContentBlock, Tool};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use systemprompt::extension::mcp::{McpToolset, ToolsetCall};
use systemprompt::identifiers::McpServerId;
use systemprompt::manifest::ConfigView;
use systemprompt::mcp::host::ToolsetBuildResult;
use systemprompt::models::RequestContext;
use systemprompt::system::HostContext;

pub use tools::{
    ActionsInput, BindInput, BoundOutput, Confirm, KeepInput, KeptOutput, ProposedOutput,
    SourceRef, list_tools,
};

pub const TOOLSET_ID: &str = "artifacts";

const INSTRUCTIONS: &str = "Artifacts the person keeps. Choose the smallest thing that fits: \
nothing (answer in chat) for a one-off answer; a session artifact (artifact_create) for something \
to look at in this conversation; artifact_keep for a table, list, chart, metrics tiles or a \
one-level dashboard they will come back to; then artifact_bind only when they want the data to \
stay current, and artifact_propose_actions only when they asked for a button. If you are unsure \
whether they want live data or a snapshot, ask one short question first. Never guess field \
names: artifact_bind returns the real ones when a path is wrong. You only propose a binding or \
an action; the person confirms it the first time they open the artifact.";

#[derive(Debug)]
pub struct ArtifactsToolset {
    server: McpServerId,
    api: String,
    http: reqwest::Client,
    policy: policy::PolicyView,
}

impl ArtifactsToolset {
    #[must_use]
    pub fn new(server: McpServerId, api_internal_url: &str, services_dir: &Path) -> Self {
        Self {
            server,
            api: api_internal_url.trim_end_matches('/').to_owned(),
            http: reqwest::Client::new(),
            policy: policy::load(services_dir),
        }
    }
}

pub fn build(host: &HostContext, server: &McpServerId) -> ToolsetBuildResult {
    let config = host.state().get::<Arc<ConfigView>>()?;
    Ok(Some(Box::new(ArtifactsToolset::new(
        server.clone(),
        &config.api_internal_url,
        Path::new(&config.services_path),
    ))))
}

fn input<T: DeserializeOwned>(args: Value) -> Result<T, McpError> {
    serde_json::from_value(args).map_err(|error| drive::unfit("the input", &error))
}

fn answer<T: Serialize>(output: Result<T, McpError>) -> CallToolResult {
    let value = output.and_then(|output| {
        serde_json::to_value(output)
            .map_err(|error| McpError::internal_error(error.to_string(), None))
    });
    match value {
        Ok(value) => {
            let mut result = CallToolResult::success(vec![ContentBlock::text(value.to_string())]);
            result.structured_content = Some(value);
            result
        },
        Err(error) => CallToolResult::error(vec![ContentBlock::text(error.message.to_string())]),
    }
}

pub(crate) fn context_of(ctx: &RequestContext) -> Option<String> {
    Some(ctx.context_id().as_str().trim().to_owned()).filter(|id| !id.is_empty())
}

#[async_trait]
impl McpToolset for ArtifactsToolset {
    fn id(&self) -> &str {
        TOOLSET_ID
    }

    fn instructions(&self) -> &'static str {
        INSTRUCTIONS
    }

    fn tools(&self) -> Vec<Tool> {
        list_tools(&self.server)
    }

    async fn call(&self, call: ToolsetCall<'_>) -> Result<CallToolResult, McpError> {
        let ctx = call.caller.context();
        let bearer = ctx
            .auth_token()
            .map(|token| token.as_str().to_owned())
            .ok_or_else(|| {
                McpError::internal_error("authenticated call has no bearer token", None)
            })?;
        let args = Value::Object(call.request.arguments.clone().unwrap_or_default());
        Ok(match call.request.name.as_ref() {
            "artifact_keep" => answer(keep::keep(self, &bearer, ctx, input(args)?).await),
            "artifact_bind" => answer(bind::bind(self, &bearer, ctx, input(args)?).await),
            "artifact_propose_actions" => {
                answer(actions::propose(self, &bearer, ctx, input(args)?).await)
            },
            other => {
                return Err(McpError::invalid_params(
                    format!("unknown tool {other}"),
                    None,
                ));
            },
        })
    }
}
