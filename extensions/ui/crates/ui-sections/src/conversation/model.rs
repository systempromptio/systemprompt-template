//! What the Conversation views read: a session's row, a transcript's lines,
//! an agent to talk to and what a draft carries. A host maps what it holds
//! onto these; nothing here reads core.

use systemprompt_ui_components::locale::Elapsed;

use super::naming::{self, Heading};
use crate::row::RowRef;

/// What a session's row opens: a conversation's transcript or a run's page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SessionKind {
    #[default]
    Chat,
    Run,
}

/// Where a session stands, as its row marks and says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SessionStanding {
    #[default]
    Idle,
    Running,
    Waiting,
    Failed,
    Done,
}

/// The day group a session is listed under, by its last update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Day {
    #[default]
    Today,
    Yesterday,
    Earlier,
}

/// One session in the list, newest first as the host reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub id: RowRef,
    pub title: String,
    pub agent: String,
    pub kind: SessionKind,
    pub standing: SessionStanding,
    pub day: Day,
    pub updated: Elapsed,
}

impl SessionRow {
    // Why: a title that is empty or is the agent's name shows the agent once.
    #[must_use]
    pub fn heading(&self) -> Heading {
        naming::heading(&self.title, &self.agent)
    }
}

/// Where one tool call stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolStanding {
    Running,
    Done,
}

/// One tool call of a reply: its name and what it was asked, as given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub name: String,
    pub detail: String,
    pub standing: ToolStanding,
}

/// Where one step of a plan stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepStanding {
    Pending,
    Active,
    Done,
}

/// One step of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub text: String,
    pub standing: StepStanding,
}

/// Something the agent made that opens on its own page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactCard {
    pub id: RowRef,
    pub title: String,
    pub kind: String,
}

/// One item of a transcript in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    // Why: `at` is when it was sent in the host's words, absent for a line
    // the session's own record holds that this device did not send.
    Mine { text: String, at: Option<String> },
    Reply { text: String, complete: bool },
    // Why: a run of tool calls with nothing said between them.
    Tools(Vec<ToolCall>),
    Plan(Vec<PlanStep>),
    Artifact(ArtifactCard),
}

impl Line {
    // Why: the words Copy and Select text act on; a card has none.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Mine { text, .. } | Self::Reply { text, .. } if !text.trim().is_empty() => {
                Some(text)
            },
            _ => None,
        }
    }
}

/// An agent a conversation can be started with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgentChoice {
    pub name: String,
    pub description: String,
}

impl AgentChoice {
    // Why: the instance supplies no display name yet, so the identifier is
    // read out as one.
    #[must_use]
    pub fn label(&self) -> String {
        naming::agent_display(&self.name)
    }
}

/// What a mention names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MentionKind {
    Document,
    Person,
}

/// One thing a draft can mention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub id: RowRef,
    pub kind: MentionKind,
    pub label: String,
    pub detail: String,
}

/// Where a draft's attachment is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentStanding {
    Uploading { percent: u8 },
    Ready,
    Refused { reason: String },
}

/// One file a draft carries.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate a draft's upload and its standing, not an LLM message attachment
pub struct Attachment {
    pub name: String,
    pub standing: AttachmentStanding,
}
