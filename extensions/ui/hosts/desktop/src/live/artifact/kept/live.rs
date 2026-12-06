//! One live step of a kept artifact through the person's broker: read the
//! manifest and permissions, declare, decide a connector, refresh (approve and
//! call in one step, the result projected at the binding and never written
//! back), or run an action's tool. Every step names the chat's owned context;
//! a chat that has none yet is given one first, and the one made is reported
//! so the chat's record holds it.

// JSON: MCP-protocol boundary, a tool's input and result are schema-less.
use serde_json::Value;
use systemprompt_artifact_wire::source::data_of;
use systemprompt_artifact_wire::{self as wire, Binding};
use systemprompt_models::documents::live_pages::{
    Capabilities, LivePageManifestView, LivePagePermissions,
};
use systemprompt_ui_sections::artifact::LiveRefusal;
use systemprompt_ui_sections::row::RowRef;

use super::keep::owned_context;
use super::refusal;
use super::seam::{KeptSeam, On};

const CONTEXT_NAME: &str = "Kept artifacts";

#[derive(Debug, Clone)]
pub(crate) enum LiveStep {
    Read,
    Declare(Capabilities),
    Consent {
        server: String,
        allow: bool,
    },
    Refresh(Binding),
    Action {
        action: String,
        server: String,
        tool: String,
        // JSON: an MCP tool's input and result are free-form JSON.
        input: Value,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct LiveJob {
    pub row: RowRef,
    pub document: String,
    pub context: Option<String>,
    pub step: LiveStep,
}

#[derive(Debug, Clone)]
pub(crate) enum LiveOutcome {
    Read {
        view: Box<LivePageManifestView>,
        permissions: Option<Box<LivePagePermissions>>,
    },
    Declared,
    Consented(bool),
    Refreshed {
        body: wire::Body,
        missing: Vec<String>,
    },
    Ran(String),
    Refused(LiveRefusal),
}

// Why: answers the outcome and the context made for a chat that had none.
pub(crate) async fn run_owned(seam: &dyn KeptSeam, job: &LiveJob) -> (LiveOutcome, Option<String>) {
    match owned_context(seam, job.context.clone(), CONTEXT_NAME).await {
        Ok(context) => {
            let made = job.context.is_none().then(|| context.clone());
            let owned = LiveJob {
                context: Some(context),
                ..job.clone()
            };
            (run(seam, &owned).await, made)
        },
        Err(r) => (LiveOutcome::Refused(refusal::of(r)), None),
    }
}

pub(crate) async fn run(seam: &dyn KeptSeam, job: &LiveJob) -> LiveOutcome {
    let document = On {
        document: job.document.clone(),
        context: job.context.clone(),
    };
    let done = match &job.step {
        LiveStep::Read => match seam.manifest(document.clone()).await {
            Ok(view) => Ok(LiveOutcome::Read {
                view: Box::new(view),
                permissions: seam.permissions(document).await.ok().map(Box::new),
            }),
            Err(r) => Err(r),
        },
        LiveStep::Declare(capabilities) => {
            seam.declare(document, capabilities.clone())
                .await
                .map(|view| {
                    if view.declared {
                        LiveOutcome::Declared
                    } else {
                        LiveOutcome::Refused(LiveRefusal::NotDeclared)
                    }
                })
        },
        LiveStep::Consent { server, allow } => seam
            .decide(document, server.clone(), *allow)
            .await
            .map(|_p| LiveOutcome::Consented(*allow)),
        LiveStep::Refresh(binding) => seam
            .approve_and_call(
                document,
                binding.server.clone(),
                binding.tool.clone(),
                binding.input.clone(),
            )
            .await
            .map(|result| refreshed(&result, binding)),
        LiveStep::Action {
            action,
            server,
            tool,
            input,
        } => seam
            .approve_and_call(document, server.clone(), tool.clone(), input.clone())
            .await
            .map(|_result| LiveOutcome::Ran(action.clone())),
    };
    done.unwrap_or_else(|r| LiveOutcome::Refused(refusal::of(r)))
}

// Why: projection paths are rooted at the tool's data, not its envelope.
// JSON: an MCP tool's input and result are free-form JSON.
fn refreshed(result: &Value, binding: &Binding) -> LiveOutcome {
    let projected = wire::project_binding(data_of(result), binding);
    let missing = projected.missing.into_iter().map(|m| m.path).collect();
    projected
        .body
        .map_or(LiveOutcome::Refused(LiveRefusal::ToolError), |body| {
            LiveOutcome::Refreshed { body, missing }
        })
}
