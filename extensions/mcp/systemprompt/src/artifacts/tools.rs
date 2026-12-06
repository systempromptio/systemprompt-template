//! The three artifact tools: their inputs, outputs and descriptions, and the
//! tool list the host serves.

use std::sync::Arc;

use rmcp::model::Tool;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use systemprompt::identifiers::McpServerId;

pub(super) const DESCRIPTIONS: [(&str, &str); 3] = [
    (
        "artifact_keep",
        "Keep an artifact as a Drive document the person can reopen, pin and share, \
under Artifacts/<project>/<conversation>. Use it only when the person wants something that lasts: \
a table, list, chart, metrics tiles or a one-level dashboard they will come back to. For a one-off \
answer, use nothing: answer in chat. For a snapshot, keep without a binding; for data that should \
stay current, pass binding (and any actions) here, at creation, where it is checked like artifact_bind. If you are unsure whether they want live data or a \
snapshot, ask one short question first. Body shapes are listed in the schema. Never guess field \
names.",
    ),
    (
        "artifact_bind",
        "Propose that an already kept artifact reads its data from one MCP tool. The tool is run \
once as the person, to check the projection; paths are rooted at the tool's structured result, \
and when it returns no rows the column names are reported unverified. Agents may not replace a \
kept document, so this writes a proposal the person accepts (or, if the instance refuses one, a \
new kept document that supersedes the old; the result says which). \
Never guess field names: if a path is wrong, this tool returns the real field names at that point, \
so fix the paths and call it again. Nothing runs later until the person confirms the connector and \
tool the first time they open the artifact, and each refresh is their own press. If a snapshot is \
enough, do not bind; if a one-off answer will do, answer in chat; if you are unsure whether they \
want live data, ask one short question.",
    ),
    (
        "artifact_propose_actions",
        "Propose buttons on an already kept artifact (written as a proposal the person accepts, \
or a superseding new document; the result says which): a tool the person may run \
(each press asks them to approve it) or a prompt sent back to you. Propose an action only when the \
person asked for one. Only tools this instance opens to artifacts can be run; others are refused \
with a reason. An action with the id of an existing one replaces it. If no button is wanted, answer \
in chat; if you are unsure what the button should do, ask one short question. Never guess field \
names or tool names.",
    ),
];

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceRef {
    #[schemars(description = "The session artifact's id this was kept from")]
    pub artifact: String,
    #[schemars(description = "The session artifact's version")]
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeepInput {
    #[schemars(description = "Short title; also the document name")]
    pub title: String,
    #[schemars(
        description = "The body, tagged by `type`: text {markdown}; table {columns:[{key,label,numeric?}], rows:[[cell]]}; list {items:[{title,detail?,done?}]}; chart {kind: bar|line|pie, x_label?, y_label?, series:[{name, points:[{label,value}]}]}; form {fields, submit_label?}; metrics {tiles:[{label,value,unit?,delta?,good_when: higher|lower?}]}; dashboard {blocks:[{title?, span: one|two|full, body}]} (one level, no nested dashboard)"
    )]
    // JSON: the agent's body, parsed into the typed artifact body by keep
    pub body: Value,
    #[schemars(description = "Project folder; defaults to Chats")]
    pub project: Option<String>,
    #[schemars(
        description = "Conversation folder; defaults to the first 8 characters of this conversation's id"
    )]
    pub conversation: Option<String>,
    #[schemars(description = "The session artifact this keeps, when there is one")]
    pub source: Option<SourceRef>,
    #[schemars(
        description = "Optional live binding, checked by running the tool once: {server, tool, input, projection, freshness?} as in artifact_bind"
    )]
    #[serde(default)]
    pub binding: Option<BindSpec>,
    // JSON: each action is parsed into a typed action by keep, or refused
    #[schemars(description = "Optional actions, as in artifact_propose_actions")]
    #[serde(default)]
    pub actions: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BindSpec {
    pub server: String,
    pub tool: String,
    // JSON: the bound tool's own input, whose shape that tool defines
    #[serde(default)]
    pub input: Value,
    // JSON: parsed into the typed projection by bind, which reports a misfit
    pub projection: Value,
    // JSON: parsed into the typed freshness by bind
    pub freshness: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeptOutput {
    pub document_id: String,
    pub revision_id: String,
    pub name: String,
    pub folder: String,
    pub context: Option<String>,
    pub proposed: bool,
    pub preview: Option<String>,
    pub unverified: Vec<String>,
    pub needs_confirm: Option<Confirm>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BindInput {
    #[schemars(description = "The kept artifact's document id (from artifact_keep)")]
    pub document_id: String,
    #[schemars(description = "MCP server id, e.g. systemprompt")]
    pub server: String,
    #[schemars(description = "Tool name on that server")]
    pub tool: String,
    // JSON: the bound tool's own input, whose shape that tool defines
    #[schemars(description = "The tool's input, as you would call it")]
    #[serde(default)]
    pub input: Value,
    // JSON: parsed into the typed projection by bind, which reports a misfit
    #[schemars(
        description = "Projection tagged by `into`: text {path}; table {rows, columns:[{key,label,path,numeric?}]}; list {items,title,detail?,done?}; metrics {tiles:[{label,value,unit?,delta?,good_when?}]}; chart {kind,points,label,value,series}. Paths are dotted (deals.0.name) and rooted at the tool's structured result; row paths are relative to each row"
    )]
    pub projection: Value,
    // JSON: parsed into the typed freshness by bind
    #[schemars(description = "Optional {max_age_seconds?, refresh: manual|on_open}")]
    pub freshness: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Confirm {
    pub server: String,
    pub tools: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BoundOutput {
    pub document_id: String,
    pub revision_id: String,
    pub preview: String,
    pub needs_confirm: Confirm,
    pub proposed: bool,
    pub proposal_id: Option<String>,
    pub unverified: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ActionsInput {
    #[schemars(description = "The kept artifact's document id")]
    pub document_id: String,
    // JSON: parsed into typed actions by actions_of, which reports a misfit
    #[schemars(
        description = "Actions: {id, label, run: {kind: tool, server, tool, input} | {kind: prompt, text}, confirm?}"
    )]
    pub actions: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ProposedOutput {
    pub document_id: String,
    pub revision_id: String,
    pub needs_confirm: Confirm,
    pub proposed: bool,
    pub proposal_id: Option<String>,
    pub note: Option<String>,
}

pub(super) const CONFIRM_NOTE: &str =
    "The person confirms this the first time they open the artifact.";

pub(super) fn description(name: &str) -> &'static str {
    DESCRIPTIONS
        .iter()
        .find(|(tool, _)| *tool == name)
        .map_or("", |(_, text)| text)
}

// JSON: MCP tool schema objects (input_schema / output_schema)
fn object(value: Value) -> serde_json::Map<String, Value> {
    if let Value::Object(map) = value {
        map
    } else {
        serde_json::Map::new()
    }
}

// JSON: MCP tool schema objects (input_schema / output_schema)
fn tool(name: &str, title: &str, input: Value, output: Value) -> Tool {
    let mut tool = Tool::default();
    tool.name = name.to_owned().into();
    tool.title = Some(title.to_owned());
    tool.description = Some(description(name).to_owned().into());
    tool.input_schema = Arc::new(object(input));
    tool.output_schema = Some(Arc::new(object(output)));
    tool
}

#[must_use]
pub fn list_tools(_server: &McpServerId) -> Vec<Tool> {
    vec![
        tool(
            "artifact_keep",
            "Keep an artifact",
            schemars::schema_for!(KeepInput).to_value(),
            schemars::schema_for!(KeptOutput).to_value(),
        ),
        tool(
            "artifact_bind",
            "Propose a live data binding",
            schemars::schema_for!(BindInput).to_value(),
            schemars::schema_for!(BoundOutput).to_value(),
        ),
        tool(
            "artifact_propose_actions",
            "Propose artifact actions",
            schemars::schema_for!(ActionsInput).to_value(),
            schemars::schema_for!(ProposedOutput).to_value(),
        ),
    ]
}
