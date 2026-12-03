//! How a message was posted, and the mode a conversation is in.
//!
//! [`posted_by`] decides from the request's actor, never from client input: a
//! person in a browser or app session posts as `person`; every bearer, bridge
//! or agent credential is an agent acting for its author, labelled with the
//! agent name its signed claims carry. A tool call is always an agent, so
//! [`agent_posted_by`] serves the MCP toolset.
//!
//! [`conversation_mode`] reads the latest message of each distinct author in
//! the conversation's newest [`RECENT_WINDOW`] messages: no author whose latest
//! message came through an agent is `h2h`; two or more such authors and no
//! author whose latest message they wrote themselves is `a2a`; anything else
//! (one agent-backed author, or a mix) is `a2h`.

use schemars::JsonSchema;
use serde::Serialize;
use systemprompt::models::auth::{RequestActor, UNNAMED_AGENT};

pub(crate) const RECENT_WINDOW: i64 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuthorKind {
    Person,
    Agent,
}

impl AuthorKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Agent => "agent",
        }
    }

    #[must_use]
    pub fn from_column(value: &str) -> Self {
        if value == Self::Agent.as_str() {
            Self::Agent
        } else {
            Self::Person
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedBy {
    pub kind: AuthorKind,
    pub agent_label: Option<String>,
}

#[must_use]
pub fn posted_by(actor: &RequestActor) -> PostedBy {
    match actor {
        RequestActor::Human => PostedBy {
            kind: AuthorKind::Person,
            agent_label: None,
        },
        RequestActor::Agent { name, .. } => agent(name.as_str()),
    }
}

#[must_use]
pub fn agent_posted_by(actor: &RequestActor) -> PostedBy {
    match actor {
        RequestActor::Human => agent(UNNAMED_AGENT),
        RequestActor::Agent { name, .. } => agent(name.as_str()),
    }
}

fn agent(label: &str) -> PostedBy {
    PostedBy {
        kind: AuthorKind::Agent,
        agent_label: Some(label.to_owned()),
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConversationMode {
    #[default]
    H2h,
    A2h,
    A2a,
}

#[must_use]
pub fn conversation_mode(latest_per_author: &[AuthorKind]) -> ConversationMode {
    let agents = latest_per_author
        .iter()
        .filter(|kind| **kind == AuthorKind::Agent)
        .count();
    let people = latest_per_author.len() - agents;
    match (agents, people) {
        (0, _) => ConversationMode::H2h,
        (2.., 0) => ConversationMode::A2a,
        _ => ConversationMode::A2h,
    }
}
