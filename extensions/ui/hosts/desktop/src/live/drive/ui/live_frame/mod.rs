//! A live page joined to the instance: its permissions read once it opens,
//! consent asked once (once, always or deny) before any call, each call the
//! frame asks for carried through the live-page tools seam up to the page's
//! limit, and each answer queued back for the frame.
//!
//! The frame speaks JSON-RPC ([`router`]); the instance is reached through a
//! [`seam::LivePageSeam`], over HTTP in the window and a fake in tests. The
//! web pane itself is the platform's: the replies wait in [`LiveDesk::outbox`]
//! for the pane to take.

mod flow;
mod http;
mod router;
mod run;
mod seam;
#[cfg(test)]
mod tests;

use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::{
    CallRequest, ConsentDecision, LivePagePermissions,
};

pub(crate) use flow::{intent, on_event, opened, page};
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
}
