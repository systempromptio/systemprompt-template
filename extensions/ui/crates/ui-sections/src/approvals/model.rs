//! What the Approvals views read.
//!
//! A request waiting on the person, a request decided or lapsed recently, the
//! queue of both and one request as its page shows it. The host maps what it
//! holds onto these; nothing here reads core.

use systemprompt_ui_components::locale::{Elapsed, Locale};

use super::port::Verdict;
use crate::row::RowRef;

/// What was decided about a held call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decision {
    Allowed,
    AllowedForSession,
    AllowedAlways,
    Denied,
}

/// How long the host's lasting allow holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lasting {
    #[default]
    Session,
    Always,
}

/// What an allow would grant beyond the sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Widening {
    Path { path: String, write: bool },
    Destination { host: String, port: u16 },
}

/// A request waiting on the person: the tool it holds, the redacted
/// subject, the agent that asked, how long ago and how long until it lapses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingApproval {
    pub call: RowRef,
    pub tool: String,
    pub summary: String,
    pub agent: String,
    pub asked: Elapsed,
    pub lapses_in_ms: i64,
    pub widening: Option<Widening>,
    // Why: the rule that held the call, when the host knows it.
    pub rule: Option<String>,
    // Why: the instance offers no lasting allow for some held calls (a
    // remote role's Drive write is allowed once only).
    pub lasting_offered: bool,
}

/// How a recent request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentOutcome {
    Decided(Decision),
    DecidedElsewhere(Decision),
    TimedOut,
    // Why: it lapsed before anyone decided.
    Expired,
}

/// A request decided, or lapsed, recently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentApproval {
    pub call: RowRef,
    pub tool: String,
    pub summary: String,
    pub outcome: RecentOutcome,
    pub by: Option<String>,
    pub ago: Elapsed,
}

/// Where the queue's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum QueueLoad {
    #[default]
    Loading,
    Ready,
    Failed {
        cause: String,
    },
    // Why: rows kept after a read that failed, with when they were fresh.
    Stale {
        since: Elapsed,
        cause: String,
    },
    Refused {
        reason: String,
    },
}

/// The queue page's model. `waiting` is drawn most urgent first whatever its
/// order; `recent` is drawn in its order, newest first as the host reads it;
/// `sending` names the requests whose answer is on its way.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalsModel {
    pub load: QueueLoad,
    pub waiting: Vec<WaitingApproval>,
    pub recent: Vec<RecentApproval>,
    pub sending: Vec<RowRef>,
    pub locale: Locale,
}

/// A request still waiting, as its page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingRequest {
    pub request: WaitingApproval,
    // Why: the answer on its way; every action waits while one is.
    pub sending: Option<Verdict>,
    // Why: the allow widens the sandbox and asks once more.
    pub confirming: bool,
    pub reasoning: bool,
    pub lasting: Lasting,
    // Why: why the last answer did not go through.
    pub fault: Option<String>,
}

/// What the request's page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestFace {
    Loading,
    Waiting(Box<WaitingRequest>),
    Decided(RecentApproval),
    // Why: the queue was read and holds no such request.
    Gone,
}

/// One request's page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestModel {
    pub locale: Locale,
    pub call: RowRef,
    pub face: RequestFace,
}
