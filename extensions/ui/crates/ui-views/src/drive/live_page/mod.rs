//! A live page: an HTML document of the Drive whose page calls tools as the
//! person through the instance.
//!
//! The view shows who published it and what it may call, asks consent for
//! its connectors and approval for each call that may change data (once or
//! always, or deny), and leaves a web-pane slot for the host to fill through
//! its webview platform. A refused or unavailable page says so instead. The
//! permissions panel says where the viewer stands on each connector (granted,
//! ask first, blocked) with Forget, and the status line says how many calls
//! are left, the heading being read and what the window withholds. A press
//! hands the host a [`LiveIntent`].

mod panel;
mod panel_words;
mod view;
mod words;

pub use panel::{forget_key, grant_key};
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
    pub grant: LiveGrant,
}

/// Where the viewer stands on one connector of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveGrant {
    Granted,
    AskFirst,
    Blocked,
}

/// The status line: calls left of the page's limit, the heading being read,
/// and whether the page asked for the runtime the window withholds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveStatus {
    pub calls_left: u32,
    pub limit: u32,
    pub reading: Option<String>,
    pub withheld: bool,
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
    pub status: LiveStatus,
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
    // Why: forget the decision on the page's nth connector.
    Revoke(usize),
    // Why: load the page again so its calls run their tools again.
    Refresh,
}

/// What the drawing side reports of the page's layout: where the frame's
/// slot was laid out, in whole logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveReport {
    Place {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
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
        palette(LiveIntent::Revoke(0), W::CmdForget.text(locale)),
        palette(LiveIntent::Refresh, W::CmdRefresh.text(locale)),
    ]
}
