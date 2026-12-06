//! How Approvals moves: an intent from a view, an answer from the host.
//! Nothing here reads a clock, a session or the device; every effect is a
//! request handed to the port.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::intent::ApprovalsIntent;
use super::port::{ApprovalsAnswer, ApprovalsAsked, ApprovalsPort, ApprovalsRequest, Verdict};
use super::problem::ApprovalsProblem;
use super::state::{ApprovalFeel, ApprovalsState, Deciding, Queue, Ticket};
use crate::row::RowRef;

// Why: the queue came on screen: it speaks the app's language and is read
// again each time.
pub fn enter<P: ApprovalsPort>(port: &mut P, locale: Locale) {
    port.approvals().locale = locale;
    port.request(ApprovalsRequest::Read);
    if !port.approvals().watching {
        port.approvals().watching = true;
        port.request(ApprovalsRequest::Watch);
    }
}

fn close_stages(s: &mut ApprovalsState) {
    s.confirm = None;
    s.reasoning = None;
    s.reason = TextEdit::default();
}

// Why: an answer is drawn on its way at once; a second press while one is
// in flight, or on a request that is not waiting, sends nothing.
fn decide<P: ApprovalsPort>(port: &mut P, call: RowRef, verdict: Verdict, reason: Option<String>) {
    let s = port.approvals();
    if s.sending(&call).is_some() || s.waiting(&call).is_none() {
        return;
    }
    let ticket = s.ticket();
    close_stages(s);
    s.fault = None;
    s.deciding.push(Deciding {
        ticket,
        call: call.clone(),
        verdict,
    });
    s.feels.push(match verdict {
        Verdict::Once | Verdict::Lasting => ApprovalFeel::Commit,
        Verdict::Deny => ApprovalFeel::Deny,
    });
    port.request(ApprovalsRequest::Decide {
        ticket,
        call,
        verdict,
        reason,
    });
}

// Why: an allow that widens the sandbox asks once more, with what it
// grants named, before it is sent.
fn allow<P: ApprovalsPort>(port: &mut P, call: RowRef) {
    let s = port.approvals();
    let widens = s.waiting(&call).is_some_and(|w| w.widening.is_some());
    if widens && s.sending(&call).is_none() {
        s.reasoning = None;
        s.confirm = Some(call);
        s.feels.push(ApprovalFeel::Snap);
        return;
    }
    decide(port, call, Verdict::Once, None);
}

// Why: a lasting allow is never offered for a call that widens the sandbox,
// nor for one the host does not offer it for.
fn allow_lasting<P: ApprovalsPort>(port: &mut P, call: RowRef) {
    let offered = port
        .approvals()
        .waiting(&call)
        .is_some_and(|w| w.widening.is_none() && w.lasting_offered);
    if offered {
        decide(port, call, Verdict::Lasting, None);
    }
}

fn deny<P: ApprovalsPort>(port: &mut P, call: RowRef) {
    let s = port.approvals();
    let typed = s.reason.text.trim();
    let reason =
        (s.reasoning.as_ref() == Some(&call) && !typed.is_empty()).then(|| typed.to_owned());
    decide(port, call, Verdict::Deny, reason);
}

pub fn dispatch<P: ApprovalsPort>(port: &mut P, intent: ApprovalsIntent) {
    match intent {
        ApprovalsIntent::Open(call) => {
            let s = port.approvals();
            close_stages(s);
            s.opened = Some(call.clone());
            port.request(ApprovalsRequest::Detail(call));
        },
        ApprovalsIntent::Close => {
            let s = port.approvals();
            close_stages(s);
            s.opened = None;
            port.request(ApprovalsRequest::Close);
        },
        ApprovalsIntent::Refresh => {
            port.approvals().read_failed = None;
            port.request(ApprovalsRequest::Read);
        },
        ApprovalsIntent::Allow(call) => allow(port, call),
        ApprovalsIntent::AllowLasting(call) => allow_lasting(port, call),
        ApprovalsIntent::ConfirmWiden(call) => {
            if port.approvals().confirm.as_ref() == Some(&call) {
                decide(port, call, Verdict::Once, None);
            }
        },
        ApprovalsIntent::CancelWiden => port.approvals().confirm = None,
        ApprovalsIntent::OpenReason(call) => {
            let s = port.approvals();
            if s.waiting(&call).is_some() && s.sending(&call).is_none() {
                close_stages(s);
                s.reasoning = Some(call);
            }
        },
        ApprovalsIntent::CancelReason => close_stages(port.approvals()),
        ApprovalsIntent::Deny(call) => deny(port, call),
    }
}

// Why: a request the queue does not list as waiting was recorded, here or
// elsewhere: its answer in flight and any stage open on it are done.
fn heard_queue(s: &mut ApprovalsState, queue: Queue) {
    let waits = |call: &RowRef| queue.waiting.iter().any(|w| &w.call == call);
    s.deciding.retain(|d| waits(&d.call));
    if s.confirm.as_ref().is_some_and(|call| !waits(call)) {
        s.confirm = None;
    }
    if s.reasoning.as_ref().is_some_and(|call| !waits(call)) {
        s.reasoning = None;
        s.reason = TextEdit::default();
    }
    if s.fault.as_ref().is_some_and(|(call, _)| !waits(call)) {
        s.fault = None;
    }
    s.read_failed = None;
    s.queue = Some(queue);
}

// Why: a refused answer puts the request back as waiting, with the reason.
fn decide_refused(s: &mut ApprovalsState, ticket: Ticket, problem: ApprovalsProblem) {
    let Some(at) = s.deciding.iter().position(|d| d.ticket == ticket) else {
        return;
    };
    let gone = s.deciding.remove(at);
    s.fault = Some((gone.call, problem));
    s.feels.push(ApprovalFeel::Refused);
}

pub fn answer<P: ApprovalsPort>(port: &mut P, answer: ApprovalsAnswer) {
    match answer {
        ApprovalsAnswer::Queue(queue) => heard_queue(port.approvals(), *queue),
        ApprovalsAnswer::Decided(_) => port.request(ApprovalsRequest::Read),
        ApprovalsAnswer::Refused { asked, problem } => {
            let s = port.approvals();
            match asked {
                ApprovalsAsked::Read => s.read_failed = Some(problem),
                ApprovalsAsked::Detail(call) => s.fault = Some((call, problem)),
                ApprovalsAsked::Decide(ticket) => decide_refused(s, ticket, problem),
            }
        },
    }
}
