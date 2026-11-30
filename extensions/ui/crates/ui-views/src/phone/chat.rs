//! The Chat destination: one conversation on the shared transcript with
//! the composer docked under it, and the agents a new one starts with. A
//! conversation is `chat/new` (home's Send leaves its draft for it to take
//! and send) or `chat/c/<context>` (a past one, opened from the drawer);
//! `chat` alone, or `chat/agents`, is the agents page the composer's agent
//! chip opens. The host holds the one conversation the shell asks for
//! ([`ChatAsk`]) and puts each state in through [`receive`], tagged with
//! the generation it was asked under, so a late state of a conversation
//! the person left is dropped.

use std::fmt;
use std::time::SystemTime;

use systemprompt_mobile::{
    AgentDirectorySnapshot, ChatHistorySnapshot, ConversationSnapshot, Feature, FeatureFault,
    MobileError,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::{Destination, PhoneShell, Route};
use crate::composer::ComposerState;
use crate::frame::SizeClass;
use crate::transcript::TranscriptState;

pub const ID: &str = "chat";
pub const LABEL: &str = "Chat";
pub const NEW: &str = "new";
pub const AGENTS: &str = "agents";
/// The page prefix of a past conversation: `chat/c/<context>`.
pub const PAST: &str = "c/";

/// What a route of this destination shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatPage {
    Agents,
    New,
    Past(String),
}

#[must_use]
pub fn page_of(route: &Route) -> Option<ChatPage> {
    if route.destination != ID {
        return None;
    }
    match route.page.as_deref() {
        None | Some(AGENTS) => Some(ChatPage::Agents),
        Some(NEW) => Some(ChatPage::New),
        Some(page) => page
            .strip_prefix(PAST)
            .filter(|context| !context.is_empty())
            .map(|context| ChatPage::Past(context.to_owned())),
    }
}

#[must_use]
pub fn past_route(context: &str) -> Route {
    Route {
        destination: ID.to_owned(),
        page: Some(format!("{PAST}{context}")),
    }
}

/// The conversation the shell asked the host to hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    New { agent: String },
    Past(String),
}

/// Where opening the held conversation stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Opening {
    #[default]
    Opening,
    Open,
    Failed {
        cause: String,
    },
    Refused {
        cause: String,
    },
}

/// What a press in a conversation asks the host to do with the library's
/// chat. Text the person wrote and file bytes are never logged.
#[derive(Clone, PartialEq, Eq)]
pub enum ChatAsk {
    Start {
        agent: String,
        generation: u64,
    },
    Open {
        context: String,
        generation: u64,
    },
    Release,
    Send {
        text: String,
    },
    Dictated {
        words: String,
    },
    Attach {
        name: String,
        mime: String,
        bytes: Vec<u8>,
    },
    Detach {
        index: u32,
    },
    Stop,
    Retry,
    RefreshAgents,
    RefreshHistory,
    NextHistory,
}

impl fmt::Debug for ChatAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start { agent, generation } => {
                write!(f, "Start {{ agent: {agent:?}, generation: {generation} }}")
            },
            Self::Open {
                context,
                generation,
            } => {
                write!(
                    f,
                    "Open {{ context: {context:?}, generation: {generation} }}"
                )
            },
            Self::Release => f.write_str("Release"),
            Self::Send { .. } => f.write_str("Send"),
            Self::Dictated { .. } => f.write_str("Dictated"),
            Self::Attach { mime, .. } => write!(f, "Attach {{ mime: {mime:?} }}"),
            Self::Detach { index } => write!(f, "Detach {{ index: {index} }}"),
            Self::Stop => f.write_str("Stop"),
            Self::Retry => f.write_str("Retry"),
            Self::RefreshAgents => f.write_str("RefreshAgents"),
            Self::RefreshHistory => f.write_str("RefreshHistory"),
            Self::NextHistory => f.write_str("NextHistory"),
        }
    }
}

/// What the Chat destination holds: the agents and the history the host
/// watches, the conversation it holds and its latest state, the transcript
/// and composer drawn from it, and the agent the next new one starts with.
#[derive(Default)]
pub struct ChatState {
    pub agents: Option<AgentDirectorySnapshot>,
    pub agents_at: Option<SystemTime>,
    pub history: Option<ChatHistorySnapshot>,
    pub history_at: Option<SystemTime>,
    pub snapshot: Option<ConversationSnapshot>,
    pub at: Option<SystemTime>,
    pub held: Option<Held>,
    pub opening: Opening,
    pub generation: u64,
    pub transcript: TranscriptState,
    pub composer: ComposerState,
    pub chosen: Option<String>,
    pub(super) sent: usize,
}

// Why: the draft is what the person wrote, which no log line carries.
impl fmt::Debug for ChatState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChatState")
            .field("held", &self.held)
            .field("opening", &self.opening)
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

// Why: a policy refusal is drawn as one with its words, a missing
// conversation and every other fault as a failure.
#[must_use]
pub const fn cause(fault: &FeatureFault) -> &'static str {
    match fault {
        FeatureFault::CredentialRefused => {
            "The instance no longer accepts this sign-in. Sign in again."
        },
        FeatureFault::Forbidden { .. } => "This account may not use this conversation.",
        FeatureFault::PolicyDenied => "A policy of the instance refuses this conversation.",
        FeatureFault::NotFound { .. } => "The instance no longer holds this conversation.",
        FeatureFault::Limit { .. } => "The instance is limiting requests. Try again shortly.",
        FeatureFault::BelowMinimumVersion => {
            "This app is older than the instance accepts. Update it."
        },
        FeatureFault::Network { .. } => "The instance could not be reached.",
        FeatureFault::Protocol { .. } => "The instance answered in a way this app cannot read.",
    }
}

/// Where opening a conversation ended when the library refused it.
#[must_use]
pub fn opening_of(error: &MobileError) -> Opening {
    match error {
        MobileError::Forbidden | MobileError::PolicyDenied => Opening::Refused {
            cause: cause(&FeatureFault::PolicyDenied).to_owned(),
        },
        MobileError::Faulted { fault } => match fault {
            FeatureFault::Forbidden { .. } | FeatureFault::PolicyDenied => Opening::Refused {
                cause: cause(fault).to_owned(),
            },
            other => Opening::Failed {
                cause: cause(other).to_owned(),
            },
        },
        MobileError::NotFound => Opening::Failed {
            cause: cause(&FeatureFault::NotFound { error_key: None }).to_owned(),
        },
        _ => Opening::Failed {
            cause: super::phase::OFFLINE.to_owned(),
        },
    }
}

/// The Chat destination, listed in `destinations::ALL` as `&chat::CHAT`.
/// It is reached from home, the drawer's history and the composer, not
/// from the drawer's foot.
#[derive(Debug, Clone, Copy)]
pub struct Chat;

pub static CHAT: Chat = Chat;

impl Destination for Chat {
    fn id(&self) -> &'static str {
        ID
    }

    fn feature(&self) -> Feature {
        Feature::Chat
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn icon(&self) -> &'static Icon {
        &glyphs::SPARKLE
    }

    fn count(&self, _shell: &PhoneShell) -> Option<u64> {
        None
    }

    fn in_drawer(&self) -> bool {
        false
    }

    fn page(&self, t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
        super::chat_page::page(t, shell, route, size)
    }

    fn composer(
        &self,
        t: &'static Tokens,
        shell: &PhoneShell,
        route: &Route,
        size: SizeClass,
    ) -> Option<El> {
        super::chat_page::composer(t, shell, route, size)
    }
}
