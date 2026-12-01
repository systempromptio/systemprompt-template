//! The Approvals destination: the shared approvals page fed from the
//! library's approval queue, the number waiting beside it in the drawer,
//! and each request on its own page (`approvals/request/<call>`) drawn as
//! the transcript's approval card with a reason for Deny. The host puts an
//! [`ApprovalsSlot`] under [`ID`] and keeps it, refreshing it in place
//! ([`ApprovalsSlot::refresh`]) so what the person started (an answer in
//! flight, the confirm step) survives each new snapshot.

use std::collections::BTreeMap;
use std::time::SystemTime;

use systemprompt_mobile::{ApprovalsSnapshot, Feature};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextEdit};

use super::approvals_card::card_page;
use super::approvals_model::model;
use super::{Destination, HostAction, PhoneShell, Route};
use crate::approvals::{ApprovalsIntent, ApprovalsModel, approvals};
use crate::frame::SizeClass;
use crate::transcript::{RowRef, TranscriptIntent};

pub const ID: &str = "approvals";
pub const LABEL: &str = "Approvals";
/// The page prefix of a request's route: `approvals/request/<call>`.
pub const REQUEST: &str = "request/";
/// The key of the Deny reason in the shell's drafts.
pub const REASON: &str = "approvals-reason";

/// A person's answer, as the shell asks the host to send it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    AllowForSession,
    Deny { feedback: Option<String> },
}

/// What the Approvals destination asks the host to do with the library's
/// approval queue. A call is named by its id as the snapshot spells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalsAsk {
    Refresh,
    Open(String),
    ReleaseOpened,
    Decide { call: String, decision: Decision },
    Tick,
}

/// What the Approvals destination reads: the library's latest snapshot and
/// the clock it was read at, the page read from it, and what the person
/// started here that the snapshot does not carry.
#[derive(Debug, Clone)]
pub struct ApprovalsSlot {
    pub snapshot: ApprovalsSnapshot,
    pub now: SystemTime,
    pub list: ApprovalsModel,
    pub(super) sent: BTreeMap<String, Decision>,
    pub(super) confirming: Option<String>,
    opened: Option<String>,
    ticked: Option<SystemTime>,
}

impl ApprovalsSlot {
    #[must_use]
    pub fn new(snapshot: ApprovalsSnapshot, now: SystemTime) -> Self {
        Self {
            list: model(&snapshot, now),
            snapshot,
            now,
            sent: BTreeMap::new(),
            confirming: None,
            opened: None,
            ticked: None,
        }
    }

    pub fn refresh(&mut self, snapshot: ApprovalsSnapshot, now: SystemTime) {
        self.list = model(&snapshot, now);
        self.snapshot = snapshot;
        self.now = now;
    }

    // Why: the earliest lapse among the waiting requests; the queue reports
    // a lapsed one as timed out only when it is ticked.
    fn next_lapse(&self) -> Option<SystemTime> {
        self.snapshot
            .pending
            .iter()
            .map(|view| SystemTime::from(view.expires_at))
            .min()
    }
}

/// Puts the library's latest approvals in the shell, keeping what the
/// person started on the slot already there.
pub fn receive(shell: &mut PhoneShell, snapshot: ApprovalsSnapshot, now: SystemTime) {
    match shell.slots.get_mut::<ApprovalsSlot>(ID) {
        Some(held) => held.refresh(snapshot, now),
        None => shell.slots.put(ID, ApprovalsSlot::new(snapshot, now)),
    }
}

/// The call a route opens, if it is a request's page of this destination.
#[must_use]
pub fn request_of(route: &Route) -> Option<&str> {
    (route.destination == ID)
        .then_some(route.page.as_deref())
        .flatten()
        .and_then(|page| page.strip_prefix(REQUEST))
        .filter(|call| !call.is_empty())
}

#[must_use]
pub fn request_route(call: &str) -> Route {
    Route {
        destination: ID.to_owned(),
        page: Some(format!("{REQUEST}{call}")),
    }
}

pub(super) fn slot(shell: &PhoneShell) -> Option<&ApprovalsSlot> {
    shell.slots.get::<ApprovalsSlot>(ID)
}

fn ask(shell: &mut PhoneShell, ask: ApprovalsAsk) {
    shell.ask(HostAction::Approvals(ask));
}

/// Called by the host before it carries out the shell's asks: a request's
/// page opened (from a row or a notification) asks the queue to hold it,
/// leaving it releases it and drops the reason typed there, and a lapse
/// that has passed asks for a tick.
pub fn follow_route(shell: &mut PhoneShell, now: SystemTime) {
    let open = shell.stack.top().and_then(request_of).map(str::to_owned);
    let Some(slot) = shell.slots.get_mut::<ApprovalsSlot>(ID) else {
        return;
    };
    let mut asks = Vec::new();
    let moved = slot.opened != open;
    if moved {
        asks.push(
            open.clone()
                .map_or(ApprovalsAsk::ReleaseOpened, ApprovalsAsk::Open),
        );
        slot.opened = open;
        slot.confirming = None;
    }
    if let Some(at) = slot.next_lapse().filter(|at| *at <= now)
        && slot.ticked != Some(at)
    {
        slot.ticked = Some(at);
        asks.push(ApprovalsAsk::Tick);
    }
    if moved {
        shell.drafts.remove(REASON);
    }
    for each in asks {
        ask(shell, each);
    }
}

fn send(shell: &mut PhoneShell, intent: ApprovalsIntent) {
    match intent {
        ApprovalsIntent::Open(RowRef(call)) => shell.stack.push(request_route(&call)),
        ApprovalsIntent::Refresh => ask(shell, ApprovalsAsk::Refresh),
    }
}

fn decide(shell: &mut PhoneShell, call: String, decision: Decision) {
    if let Some(slot) = shell.slots.get_mut::<ApprovalsSlot>(ID) {
        slot.sent.insert(call.clone(), decision.clone());
        slot.confirming = None;
    }
    if matches!(decision, Decision::Deny { .. }) {
        shell.drafts.remove(REASON);
    }
    ask(shell, ApprovalsAsk::Decide { call, decision });
}

fn confirm(shell: &mut PhoneShell, call: Option<String>) {
    if let Some(slot) = shell.slots.get_mut::<ApprovalsSlot>(ID) {
        slot.confirming = call;
    }
}

/// What a press on a request's card asks: its answers go to the queue, and
/// the confirm step before an allow for the session is the shell's own.
pub(super) fn answer(shell: &mut PhoneShell, intent: TranscriptIntent) {
    match intent {
        TranscriptIntent::Approve(RowRef(call)) => decide(shell, call, Decision::Allow),
        TranscriptIntent::Deny(RowRef(call)) => {
            decide(shell, call, Decision::Deny { feedback: None });
        },
        TranscriptIntent::DenyWithFeedback(RowRef(call), feedback) => {
            decide(shell, call, Decision::Deny { feedback });
        },
        TranscriptIntent::AlwaysAllow(RowRef(call)) => confirm(shell, Some(call)),
        TranscriptIntent::CancelAlways(_) => confirm(shell, None),
        TranscriptIntent::ApproveAlways(RowRef(call)) => {
            decide(shell, call, Decision::AllowForSession);
        },
        TranscriptIntent::RetryLoad => ask(shell, ApprovalsAsk::Refresh),
        // Why: a card has no rows to open, no message to retry and no
        // history to page through.
        TranscriptIntent::ToggleRow(_)
        | TranscriptIntent::Retry(_)
        | TranscriptIntent::JumpToEnd
        | TranscriptIntent::LoadEarlier
        | TranscriptIntent::CopyMessage(_)
        | TranscriptIntent::RevertTo(_) => {},
    }
}

pub(super) fn reason(shell: &mut PhoneShell) -> &mut TextEdit {
    shell.drafts.entry(REASON).or_default()
}

/// The Approvals destination, listed in `destinations::ALL` as
/// `&approvals::APPROVALS`.
#[derive(Debug, Clone, Copy)]
pub struct Approvals;

pub static APPROVALS: Approvals = Approvals;

impl Destination for Approvals {
    fn id(&self) -> &'static str {
        ID
    }

    fn feature(&self) -> Feature {
        Feature::Approvals
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn icon(&self) -> &'static Icon {
        &glyphs::SHIELD_CHECK
    }

    fn count(&self, shell: &PhoneShell) -> Option<u64> {
        slot(shell)
            .map(|slot| u64::try_from(slot.snapshot.pending.len()).unwrap_or(u64::MAX))
            .filter(|n| *n > 0)
    }

    fn page(&self, t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
        if let Some(call) = request_of(route) {
            return card_page(t, shell, call, size);
        }
        let waiting = ApprovalsModel::default();
        let model = slot(shell).map_or(&waiting, |slot| &slot.list);
        approvals(t, model, size, send)
    }
}
