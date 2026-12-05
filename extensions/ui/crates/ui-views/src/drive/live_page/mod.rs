//! A live page: an HTML document of the Drive whose page calls tools as the
//! person through the instance.
//!
//! The view shows who published it and what it may call, asks consent for
//! its connectors and approval for each call that may change data (once or
//! always, or deny), and leaves a web-pane slot for the host to fill through
//! its webview platform. A refused or unavailable page says so instead. A
//! press hands the host a [`LiveIntent`].

mod view;
mod words;

pub use view::{live_frame_key, live_page};
pub(crate) use words::LiveWords;

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::transcript::{Binding, IntoMake, Make, palette};
use words::LiveWords as W;

/// A connector the page declares, as its manifest names it, and its tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveServer {
    pub id: McpServerId,
    pub name: String,
    pub tools: Vec<LiveTool>,
}

/// A tool the page may call, and whether a call may change data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveTool {
    pub name: McpToolName,
    pub writes: bool,
}

/// What the page waits on, one at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LivePrompt {
    Consent {
        servers: Vec<McpServerId>,
    },
    Confirm {
        server: McpServerId,
        tool: McpToolName,
        summary: Vec<(String, String)>,
        connector: bool,
    },
}

/// The frame's state: the slot the host fills, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveFrame {
    Pending,
    Shown { pane: u32 },
    Refused { reason: String },
    Unavailable,
}

/// One live page as the view reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LivePage {
    pub locale: Locale,
    pub document: DocumentId,
    pub name: String,
    pub publisher: String,
    pub servers: Vec<LiveServer>,
    pub prompt: Option<LivePrompt>,
    pub frame: LiveFrame,
}

impl LivePage {
    #[must_use]
    pub fn server_name(&self, id: &McpServerId) -> String {
        self.servers
            .iter()
            .find(|s| &s.id == id)
            .map_or_else(|| id.as_str().to_owned(), |s| s.name.clone())
    }
}

/// What a press on a live page asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveIntent {
    AllowOnce,
    AllowAlways,
    Deny,
    Retry,
}

impl IntoMake<Self> for LiveIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn live_bindings(locale: Locale) -> Vec<Binding<LiveIntent>> {
    vec![
        palette(LiveIntent::AllowOnce, W::CmdAllowOnce.text(locale)),
        palette(LiveIntent::AllowAlways, W::CmdAllowAlways.text(locale)),
        palette(LiveIntent::Deny, W::CmdDeny.text(locale)),
        palette(LiveIntent::Retry, W::CmdRetry.text(locale)),
    ]
}
