//! A finished Cloud run as a chat that carries on.
//!
//! The run's transcript with its progress notes as quiet lines, a follow-up
//! field that resumes the task, the reply streaming in while Cloud works,
//! Withdraw on the turn that waits, and the reason in words when Cloud is not
//! there.
//!
//! The host reads the run's chat thread and maps it onto these models; a
//! press hands it an intent and changes nothing here. The model behind Cloud
//! is never named.

mod bindings;
mod lines;
mod view;
mod words;

pub use bindings::cloud_chat_bindings_in;
pub use lines::notes_of;
pub use view::{CLOUD_CHAT_KEY, CloudChatHost, cloud_chat};

use systemprompt_ui_components::locale::Locale;

/// Who a line of the chat is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudChatLineKind {
    Person,
    Reply,
    Note,
    Withdrawn,
}

/// One line of the chat; `key` stays the same across reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudChatLine {
    pub key: String,
    pub kind: CloudChatLineKind,
    pub text: String,
}

/// Why Cloud cannot carry the chat on, as the person meets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudUnavailable {
    Refused,
    Unpaid,
    Revoked,
    Unreachable,
    Withheld,
}

/// Where the chat stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloudChatPhase {
    #[default]
    Loading,
    Ready,
    Replying,
    Waiting {
        attempt: u8,
    },
    Unavailable(CloudUnavailable),
    Stranded,
    Gone,
}

/// The chat as the view draws it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudChatModel {
    pub phase: CloudChatPhase,
    pub title: String,
    pub lines: Vec<CloudChatLine>,
    // Why: the reply as it streams, before its text has ended.
    pub live: String,
    // Why: the latest progress note of the reply in flight.
    pub note: Option<String>,
    pub locale: Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudChatIntent {
    Back,
    Send,
    Withdraw,
    Retry,
}
