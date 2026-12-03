//! The remote pages' own view of a paired desktop and its sessions, in the
//! groups the Dynwork phone model draws: turns, tool groups, collapsed
//! reasoning, the pending question and permission requests.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::DeviceId;
use systemprompt_identifiers::engine::{PermissionId, QuestionId, SessionId};

/// The desktop this phone paired with, as the pairing named it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePairedDesktop {
    pub id: DeviceId,
    pub instance: String,
}

/// Why the desktop did not take the last thing the phone sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteActionFault {
    NotPaired,
    Refused,
    Link,
}

/// One paired desktop in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteDesktopRow {
    pub id: DeviceId,
    pub name: String,
    pub instance: String,
    pub online: bool,
    pub last_seen: Option<DateTime<Utc>>,
}

/// Where a session stands, as one word on its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteStatus {
    #[default]
    Done,
    Working,
    NeedsYou,
    Error,
}

/// One session of the open desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSessionRow {
    pub id: SessionId,
    pub title: String,
    pub project: String,
    pub status: RemoteStatus,
    pub updated: DateTime<Utc>,
    pub background: u32,
}

/// How one tool call went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteToolStatus {
    Running,
    Done,
    Error,
}

/// One tool call inside a group, on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteTool {
    pub name: String,
    pub label: String,
    pub status: RemoteToolStatus,
}

/// One choice a question offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteOption {
    pub label: String,
    pub description: Option<String>,
}

/// One question of a form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteQuestionItem {
    pub header: Option<String>,
    pub question: String,
    pub options: Vec<RemoteOption>,
    pub multiple: bool,
}

/// A question the agent asks, pending until answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteQuestion {
    pub id: QuestionId,
    pub items: Vec<RemoteQuestionItem>,
    pub pending: bool,
}

/// A permission a tool waits on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePermission {
    pub id: PermissionId,
    pub action: String,
    pub resources: Vec<String>,
    pub message: Option<String>,
}

/// One thing a turn shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteBlock {
    Text {
        text: String,
        streaming: bool,
    },
    Reasoning {
        text: String,
        running: bool,
        seconds: Option<u32>,
    },
    Tools {
        tools: Vec<RemoteTool>,
        running: u32,
        failed: u32,
    },
    Question(RemoteQuestion),
    Permission(RemotePermission),
    Error(String),
    Other(String),
}

/// How a turn ended, or that it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteTurnStatus {
    Running,
    #[default]
    Done,
    Error,
    Interrupted,
}

/// One prompt and what came of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteTurn {
    pub id: String,
    pub user: Option<String>,
    pub blocks: Vec<RemoteBlock>,
    pub status: RemoteTurnStatus,
}

/// One open session: its row, its turns and what blocks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSession {
    pub row: RemoteSessionRow,
    pub turns: Vec<RemoteTurn>,
    pub questions: Vec<RemoteQuestion>,
    pub permissions: Vec<RemotePermission>,
}

impl RemoteSession {
    #[must_use]
    pub fn running(&self) -> bool {
        self.turns
            .last()
            .is_some_and(|t| t.status == RemoteTurnStatus::Running)
    }
}
