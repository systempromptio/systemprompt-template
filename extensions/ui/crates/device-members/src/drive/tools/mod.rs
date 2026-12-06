//! The Drive as agent tools (search, list, read, propose an edit, create,
//! comment, trash, rename, move): each asks the gate under `drive` and answers
//! `crate::drive::agent`'s text. A tool's input is first completed
//! from the subject the session is bound to in the working pane
//! ([`WorkBindings`]); a tool may also answer typed metadata for the shell.
//! A write (create, comment, propose an edit, trash, rename, move) is held,
//! when it is asked about, for the engine's server and its tool with its
//! [`DriveWrite`] as the input, and a held write names its held call on the
//! request it sends, so the instance spends the allow of exactly that write.
//!
//! Before its owner is asked, a held write is checked with the instance
//! (`DriveClient::check_held_write`): a write the instance would refuse is
//! answered with that refusal and no one is asked, and a check that cannot be
//! made (no instance, a failed request, an unexpected answer) asks no one
//! either. `Tool` is the engine's `dyn` contract, hence `#[async_trait]` on its
//! impl.

mod lifecycle;
mod read;
mod write;

use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::work::model::WorkContext;
use async_trait::async_trait;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use systemprompt::engine::tools::{Tool, ToolContext, ToolError, ToolOutput};
use systemprompt::identifiers::CallId;
use systemprompt::identifiers::engine::SessionId;
use systemprompt::models::session::permission::PermissionRequest;
use systemprompt::models::sessions::{DriveWrite, HeldTarget};

use self::lifecycle::{Move, Rename, Trash};
use self::read::{List, Read, Search};
use self::write::{Comment, Create, DrivePropose};
use super::handle::DriveHandle;
use crate::drive::agent;
use crate::work::WorkBindings;
use systemprompt::drive::client::DriveClient;
use systemprompt::drive::error::DriveError;

pub const PERMISSION: &str = DriveWrite::PERMISSION;
pub const TOOL_NAMES: [&str; 9] = [
    Search::NAME,
    List::NAME,
    Read::NAME,
    DrivePropose::NAME,
    Create::NAME,
    Comment::NAME,
    Trash::NAME,
    Rename::NAME,
    Move::NAME,
];
const INPUT_REFUSED: &str =
    "An id in the input is not a Drive id; take ids from a listing or a read.";
const UNAVAILABLE: &str = "No instance is signed in, so the Drive cannot be reached.";
const SCOPES: [&str; 3] = ["mine", "shared", "recent"];

pub(crate) fn drive_tools(handle: &DriveHandle, work: &WorkBindings) -> Vec<Arc<dyn Tool>> {
    vec![
        DriveTool::<Search>::shared(handle, work),
        DriveTool::<List>::shared(handle, work),
        DriveTool::<Read>::shared(handle, work),
        DriveTool::<DrivePropose>::shared(handle, work),
        DriveTool::<Create>::shared(handle, work),
        DriveTool::<Comment>::shared(handle, work),
        DriveTool::<Trash>::shared(handle, work),
        DriveTool::<Rename>::shared(handle, work),
        DriveTool::<Move>::shared(handle, work),
    ]
}

pub(super) struct ToolAnswer {
    text: String,
    // JSON: per-tool metadata the engine stores with the call, from a typed struct.
    metadata: Option<Value>,
}

impl ToolAnswer {
    fn with_metadata<T: serde::Serialize>(text: String, metadata: &T) -> Self {
        Self {
            text,
            // Why: discard-ok: metadata of ids and tags always encodes; without it the shell reads
            // the text.
            metadata: serde_json::to_value(metadata).ok(),
        }
    }
}

impl From<String> for ToolAnswer {
    fn from(text: String) -> Self {
        Self {
            text,
            metadata: None,
        }
    }
}

// JSON: a tool's input schema, derived from its input type with every
// subschema inlined.
fn derived_schema<T: JsonSchema>() -> Value {
    let mut schema = SchemaSettings::draft2020_12()
        .with(|settings| settings.inline_subschemas = true)
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value();
    if let Value::Object(map) = &mut schema {
        map.remove("$schema");
        map.remove("title");
    }
    schema
}

trait DriveOperation: Send + Sync + 'static {
    type Input: DeserializeOwned + Send;
    const NAME: &'static str;
    const TITLE: &'static str;
    const DESCRIPTION: &'static str;

    // JSON: a tool's input schema is JSON Schema, handed to the model as it is.
    fn schema() -> Value;

    fn target(_input: &Self::Input) -> String {
        "*".to_owned()
    }

    fn bind(input: Self::Input, _work: Option<&WorkContext>) -> Self::Input {
        input
    }

    fn write(_input: &Self::Input) -> Option<DriveWrite> {
        None
    }

    fn failure(error: &DriveError) -> String {
        agent::failure_text(error)
    }

    fn call(
        client: DriveClient,
        input: Self::Input,
    ) -> impl Future<Output = Result<ToolAnswer, DriveError>> + Send;
}

struct DriveTool<O> {
    handle: DriveHandle,
    work: WorkBindings,
    operation: PhantomData<fn() -> O>,
}

impl<O: DriveOperation> DriveTool<O> {
    fn shared(handle: &DriveHandle, work: &WorkBindings) -> Arc<dyn Tool> {
        Arc::new(Self {
            handle: handle.clone(),
            work: work.clone(),
            operation: PhantomData,
        })
    }
}

#[async_trait]
impl<O: DriveOperation> Tool for DriveTool<O> {
    fn name(&self) -> &str {
        O::NAME
    }

    fn description(&self) -> String {
        O::DESCRIPTION.to_owned()
    }

    // JSON: the engine's tool contract carries the schema as JSON Schema.
    fn schema(&self) -> Value {
        O::schema()
    }

    fn held_target(&self) -> Option<HeldTarget> {
        DriveWrite::target_named(O::NAME)
    }

    // JSON: the write a held call is held with, from the validated model input.
    fn held_input(&self, input: &Value, session: &SessionId) -> Option<Value> {
        let input: O::Input = serde_json::from_value(input.clone()).ok()?;
        let input = O::bind(input, self.work.get(session).as_ref());
        serde_json::to_value(O::write(&input)?).ok()
    }

    // JSON: the write a held call is held with, judged by the instance first.
    async fn check_held(&self, held: &Value) -> Result<(), ToolError> {
        let write: DriveWrite = serde_json::from_value(held.clone())
            .map_err(|error| ToolError::caused(INPUT_REFUSED, error))?;
        let client = self
            .handle
            .client()
            .map_err(|error| ToolError::caused(UNAVAILABLE, error))?;
        client
            .check_held_write(&write)
            .await
            .map_err(|error| ToolError::caused(O::failure(&error), error))
    }

    // JSON: the model's tool input arrives as JSON and is checked against the
    // schema here.
    async fn run(&self, mut input: Value, ctx: &ToolContext) -> Result<ToolOutput, ToolError> {
        systemprompt::engine::tools::validate(&O::schema(), &mut input)?;
        let input: O::Input = serde_json::from_value(input)
            .map_err(|error| ToolError::caused(INPUT_REFUSED, error))?;
        let input = O::bind(input, self.work.get(&ctx.session_id).as_ref());
        let target = O::target(&input);
        ctx.ask(PermissionRequest {
            permission: PERMISSION.to_owned(),
            patterns: vec![format!("{} {target}", O::NAME)],
            always: vec![format!("{} *", O::NAME)],
            title: O::TITLE.to_owned(),
            metadata: json!({ "tool": O::NAME, "target": target }),
        })
        .await?;
        let client = self
            .handle
            .client()
            .map_err(|error| ToolError::caused(UNAVAILABLE, error))?;
        let client = if ctx.gate.held() {
            client.held(&CallId::new(ctx.call_id.as_str()))
        } else {
            client
        };
        let answer = tokio::select! {
            () = ctx.cancel.cancelled() => return Err(ToolError::Aborted),
            answer = O::call(client, input) => answer,
        };
        let answer = answer.map_err(|error| ToolError::caused(O::failure(&error), error))?;
        let output = ToolOutput::new(O::TITLE, answer.text);
        Ok(match answer.metadata {
            Some(metadata) => output.with_metadata(metadata),
            None => output,
        })
    }
}
