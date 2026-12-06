//! The `artifacts` toolset: keep a session artifact as a Drive document,
//! propose that it reads its data from one MCP tool, and propose action
//! buttons on it.
//!
//! Every write goes to core's documents routes over HTTP with the caller's
//! own agent-on-behalf bearer, so it is attributed to the agent acting for
//! the signed-in person and every document rule applies as it would to them.
//! An agent may create a document but not replace one's content, so a
//! binding and actions are best given to `artifact_keep` at creation; on an
//! artifact already kept they are written as a proposal the person accepts,
//! or kept as a new superseding document (see `revise`). Either way the
//! artifact is marked undeclared, and the person's own desktop session
//! declares the live-page manifest the first time they open it.
//!
//! Nothing here calls the live-page routes. Observed on a live instance on
//! 2026-12-05: those routes take the desktop account's bridge session
//! (audience `bridge` and `mcp`) and refuse a person's `ui` session with
//! 503, because the forward to the MCP proxy needs the `mcp` audience; a
//! declare or call also needs the chat's owned context as `x-context-id`.

mod actions;
mod bind;
mod drive;
mod keep;
mod policy;
mod revise;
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
use systemprompt_artifact_wire::WireError;

pub use tools::{
    ActionsInput, BindInput, BoundOutput, Confirm, KeepInput, KeptOutput, ProposedOutput,
    SourceRef, list_tools,
};

pub const TOOLSET_ID: &str = "artifacts";

#[derive(Debug, thiserror::Error)]
enum ArtifactFault {
    #[error("the input does not fit: {0}")]
    Input(#[source] serde_json::Error),
    #[error("{what} does not fit: {source}")]
    Unfit {
        what: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("{what}: {source}")]
    Http {
        what: &'static str,
        #[source]
        source: reqwest::Error,
    },
    #[error(transparent)]
    Invalid(WireError),
    #[error("{id} is not a kept artifact: {source}")]
    NotKept {
        id: String,
        #[source]
        source: WireError,
    },
    #[error(transparent)]
    Page(WireError),
    #[error("the tool result could not be encoded: {0}")]
    Encode(#[source] serde_json::Error),
}

// Why: rmcp's ErrorData is the MCP wire error, a code and a message; the typed
// fault is rendered into it here, where the call leaves for the client.
impl From<ArtifactFault> for McpError {
    fn from(fault: ArtifactFault) -> Self {
        let message = fault.to_string();
        match fault {
            ArtifactFault::Input(_) | ArtifactFault::Unfit { .. } | ArtifactFault::Invalid(_) => {
                Self::invalid_params(message, None)
            },
            ArtifactFault::Http { .. }
            | ArtifactFault::NotKept { .. }
            | ArtifactFault::Page(_)
            | ArtifactFault::Encode(_) => Self::internal_error(message, None),
        }
    }
}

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

// JSON: protocol boundary: the MCP tool arguments, parsed into the typed input
fn input<T: DeserializeOwned>(args: Value) -> Result<T, McpError> {
    serde_json::from_value(args).map_err(|error| ArtifactFault::Input(error).into())
}

fn answer<T: Serialize>(output: Result<T, McpError>) -> CallToolResult {
    let value = output.and_then(|output| {
        serde_json::to_value(output).map_err(|error| ArtifactFault::Encode(error).into())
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
