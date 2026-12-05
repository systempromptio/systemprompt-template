//! The farm's tool shapes: what a tool takes and what it answers.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

// JSON: the farm's workspace and origin context are objects it defines and
// echoes back; this client carries them without reading them.
use serde_json::{Map, Value};

use super::ids::FarmAgentId;
use systemprompt::routines::model::RunId;

const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// A farm task's state as the farm names it; a state newer than this client is
/// kept as it came.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FarmTaskState {
    Pending,
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Expired,
    #[serde(untagged)]
    Other(String),
}

/// Where a run stands, as a person reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmRunPhase {
    Queued,
    Running,
    Asking,
    Succeeded,
    Failed,
    Cancelled,
}

impl FarmRunPhase {
    pub const fn is_going(self) -> bool {
        matches!(self, Self::Queued | Self::Running | Self::Asking)
    }
}

/// A question a running task asked its owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmQuestion {
    pub seq: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
}

/// What a task used.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FarmUsage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
}

/// One farm task, as `farm_get_task` and `farm_list_tasks` answer it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarmTask {
    pub task_id: RunId,
    pub state: FarmTaskState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    // JSON: the origin context the launcher set, echoed by the farm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_context: Option<Map<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<FarmAgentId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<FarmQuestion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumable: Option<bool>,
    // JSON: the farm's workspace object, carried back on a continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<Map<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<FarmUsage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

impl FarmTask {
    pub const fn phase(&self) -> FarmRunPhase {
        match &self.state {
            FarmTaskState::Pending | FarmTaskState::Queued => FarmRunPhase::Queued,
            FarmTaskState::Succeeded => FarmRunPhase::Succeeded,
            FarmTaskState::Failed | FarmTaskState::Expired => FarmRunPhase::Failed,
            FarmTaskState::Cancelled => FarmRunPhase::Cancelled,
            FarmTaskState::Running | FarmTaskState::Other(_) if self.question.is_some() => {
                FarmRunPhase::Asking
            },
            FarmTaskState::Running | FarmTaskState::Other(_) => FarmRunPhase::Running,
        }
    }

    pub fn is_unread(&self) -> bool {
        let phase = self.phase();
        phase == FarmRunPhase::Asking || (!phase.is_going() && self.viewed == Some(false))
    }
}

/// One page of tasks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarmTaskPage {
    pub items: Vec<FarmTask>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// A tool a transcript message called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmToolUse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

/// One message of a task's conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmTranscriptMessage {
    pub role: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_uses: Option<Vec<FarmToolUse>>,
}

/// One page of a task's conversation; `complete` says it is the last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmTranscriptPage {
    pub messages: Vec<FarmTranscriptMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub complete: bool,
}

/// The short-lived link to a task's result document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmResultLink {
    pub url: String,
}

impl FarmResultLink {
    pub fn checked_url(&self) -> Option<Url> {
        let url = Url::parse(&self.url).ok()?;
        if !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let loopback = url.host_str().is_some_and(|host| LOOPBACK.contains(&host));
        (url.scheme() == "https" || (url.scheme() == "http" && loopback)).then_some(url)
    }
}

/// What `farm_get_task_result` answers: the link and the farm's summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmTaskResult {
    pub result: FarmResultLink,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// The result document behind a result link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarmResultDocument {
    pub result: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<FarmResultUsage>,
}

/// The turns and time a result took.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FarmResultUsage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_turns: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
}

/// Whether a task asks before it edits, runs commands or uses connectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FarmPermissionMode {
    Ask,
    Bypass,
}

/// The time limits of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmLimits {
    pub timeout_s: u32,
}

/// An MCP server a task uses through a credential of its owner, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmMcpServer {
    pub name: String,
    pub credential: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
}

/// What `farm_launch_task` takes: a prompt, or an agent with its input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FarmLaunch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<FarmAgentId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<FarmPermissionMode>,
    // JSON: the farm's workspace object (repository, ref, credential name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<Map<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<FarmMcpServer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<FarmLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gateway_identity: Option<String>,
    // JSON: what the launcher wants echoed back on the task, such as the routine it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_context: Option<Map<String, Value>>,
}

/// What `farm_launch_task` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmLaunched {
    pub task_id: RunId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<FarmTaskState>,
}

/// The farm's error body: `{error: {code, message, retryable, details}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarmFault {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<FarmFaultDetails>,
}

/// The details the client reads from a fault; the rest is kept as it came.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FarmFaultDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    // JSON: details of a fault the client does not read, kept lossless.
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}
