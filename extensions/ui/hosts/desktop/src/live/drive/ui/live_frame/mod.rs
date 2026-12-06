//! A live page joined to the instance: its permissions read once it opens,
//! consent asked once (once, always or deny) before any call, each call the
//! frame asks for carried through the live-page tools seam up to the page's
//! limit, and each answer queued back for the frame; the page's source read
//! and loaded into the window's web pane, which hands the frame's raw
//! messages here each poll ([`pane`]), with a heartbeat for a long call and a
//! budget past which it fails ([`timing`]).
//!
//! The frame speaks JSON-RPC ([`router`]); the instance is reached through a
//! [`seam::LivePageSeam`], over HTTP in the window and a fake in tests. The
//! web pane itself is the platform's: the replies wait in [`LiveDesk::outbox`]
//! for the pane to take. The page runtime is not served by the instance, so
//! its requests are withheld ([`runtime`]).

mod approve;
#[cfg(test)]
mod approve_tests;
mod flow;
mod grants;
mod http;
mod marks;
#[cfg(test)]
mod marks_place_tests;
#[cfg(test)]
mod marks_tests;
#[cfg(test)]
mod once_tests;
mod page;
mod pane;
#[cfg(test)]
mod pane_tests;
mod publish;
mod router;
mod run;
mod runtime;
mod seam;
#[cfg(test)]
mod tests;
mod timing;

use systemprompt_identifiers::{DocumentId, DocumentRevisionId, McpServerId, McpToolName};
use systemprompt_models::documents::live_pages::{
    CallRequest, ConsentDecision, LivePagePermissions,
};

use crate::platform::webview::report::Mark;

pub(crate) use flow::{intent, on_event, opened, report};
pub(crate) use marks::go_to;
pub(crate) use page::page;
pub(crate) use pane::serve;
pub(crate) use router::FrameCall;
pub(crate) use run::run;
pub(crate) use seam::{CallAnswer, LiveProblem};

// Why: the most calls one opened page makes; past it each call is refused
// until the page is opened again.
pub(crate) const CALL_LIMIT: u32 = 50;

/// Where the viewer stands on the page's connectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LiveConsent {
    #[default]
    Reading,
    Asking,
    Once,
    Always,
    Denied,
}

impl LiveConsent {
    #[must_use]
    pub const fn allows(self) -> bool {
        matches!(self, Self::Once | Self::Always)
    }
}

/// One live page as this window holds it.
#[derive(Debug, Clone, Default)]
pub struct LiveDesk {
    pub document: Option<DocumentId>,
    pub permissions: Option<LivePagePermissions>,
    pub consent: LiveConsent,
    pub calls: u32,
    // Why: calls the frame asked for while consent was still open.
    pub waiting: Vec<FrameCall>,
    // Why: replies for the frame, taken by the pane in order.
    pub outbox: Vec<String>,
    pub problem: Option<LiveProblem>,
    // Why: the page's HTML, read from the Drive, loaded into the pane.
    pub source: Option<String>,
    // Why: the slot's rectangle the view last laid out, for the pane.
    pub place: Option<[f32; 4]>,
    // Why: the height the page says it needs, the heading being read and
    // where it was scrolled, put back when the same page loads again.
    pub height: Option<u32>,
    pub heading: Option<String>,
    pub kept_scroll: Option<(DocumentId, (i64, i64))>,
    // Why: the frame's calls under way, the poll's clock in seconds, and
    // whether the page asked for the runtime this window withholds.
    pub flight: Vec<timing::InFlight>,
    pub now: f64,
    pub withheld: bool,
    // Why: the page has loaded in the pane, and the marking script last run
    // on it; the threads it marked and where the page says their marks sit.
    pub loaded: bool,
    pub marked_with: Option<String>,
    pub marked: Vec<String>,
    pub marks: Vec<Mark>,
    // Why: a heading of the index to go to once the page has loaded.
    pub jump: Option<String>,
    // Why: the pane loads the page again (Refresh data, a publish).
    pub reload: bool,
    // Why: each call sent, by the frame's id, so a write the instance holds
    // for approval can be approved and sent again; the calls waiting on the
    // viewer's approval, first shown first; the tools seen to write.
    pub sent: Vec<(u64, CallRequest)>,
    pub confirm: Vec<u64>,
    pub writes: Vec<(McpServerId, McpToolName)>,
}

/// What a live page asks of the instance.
#[derive(Debug, Clone)]
pub enum LiveCall {
    Permissions(DocumentId),
    Decide {
        document: DocumentId,
        decision: ConsentDecision,
    },
    Call {
        document: DocumentId,
        frame: u64,
        request: Box<CallRequest>,
    },
    Revoke {
        document: DocumentId,
        scope: String,
    },
    Source(DocumentId),
    Approve {
        document: DocumentId,
        frame: u64,
        request: Box<CallRequest>,
    },
    Publish {
        document: DocumentId,
        id: u64,
        html: String,
        base: DocumentRevisionId,
    },
}

/// What the instance answered a live page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveHeard {
    Permissions {
        document: DocumentId,
        result: Result<Box<LivePagePermissions>, LiveProblem>,
    },
    Decided {
        document: DocumentId,
        result: Result<Box<LivePagePermissions>, LiveProblem>,
    },
    Called {
        document: DocumentId,
        frame: u64,
        result: Result<CallAnswer, LiveProblem>,
    },
    Source {
        document: DocumentId,
        result: Result<String, LiveProblem>,
    },
    Approved {
        document: DocumentId,
        frame: u64,
        result: Result<String, LiveProblem>,
    },
    Published {
        document: DocumentId,
        id: u64,
        result: Result<String, LiveProblem>,
    },
}
