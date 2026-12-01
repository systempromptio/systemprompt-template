//! What a key does to the held request while the dock has focus. An
//! approval takes Enter to allow once, A to always allow (Enter then
//! confirms), D to deny and R to deny with a reason; a question takes Enter
//! to answer, a digit to pick and Down to walk into its options; a review
//! takes Enter to restore and a notice Enter for its primary. [ and ] step
//! through the queue, E shows more or less. Escape backs out of a stage
//! (widening, a reason); with none to back out of it lowers the request
//! where lowering keeps the person writing (a notice, a review, the Compact
//! sheet). Escape never denies and never skips. A text field (the reason, a
//! question's own answer) takes its own keys first, so these never fire
//! while one is being typed in. Once nothing else asks, focus goes back to
//! the composer.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Key, KeyEvent, Tx};

use super::request_notice::{DockNotice, NoticeKind};
use super::{DockHost, DockIntent, DockRequest, DockState, PendingQuestion, option_ref};
use crate::composer::INPUT_KEY;
use crate::transcript::{ApprovalPhase, PendingApproval, RowRef};

const fn modded(ev: &KeyEvent) -> bool {
    ev.mods.cmd || ev.mods.ctrl || ev.mods.alt
}

fn letter(ev: &KeyEvent, c: &str) -> bool {
    matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case(c))
}

fn approval_intent(a: &PendingApproval, call: RowRef, ev: &KeyEvent) -> Option<DockIntent> {
    Some(match (&a.phase, &ev.key) {
        (ApprovalPhase::Widening, Key::Enter) => DockIntent::ConfirmWiden(call),
        (ApprovalPhase::Widening, Key::Escape) => DockIntent::CancelWiden(call),
        (ApprovalPhase::GivingReason, Key::Enter) => DockIntent::Deny {
            row: call,
            feedback: a.feedback(),
        },
        (ApprovalPhase::GivingReason, Key::Escape) => DockIntent::CancelReason(call),
        (p, Key::Enter) if p.is_open() => DockIntent::Approve(call),
        (p, _) if p.is_open() && letter(ev, "a") && a.root().is_some() => DockIntent::Widen(call),
        (p, _) if p.is_open() && letter(ev, "d") => DockIntent::deny(call),
        (p, _) if p.is_open() && letter(ev, "r") => DockIntent::OpenReason(call),
        _ => return None,
    })
}

fn question_intents(
    q: &PendingQuestion,
    call: RowRef,
    ev: &KeyEvent,
    tx: &mut Tx,
) -> Option<Vec<DockIntent>> {
    Some(match &ev.key {
        Key::Enter => vec![DockIntent::Answer(call)],
        Key::Down => {
            tx.focus(option_ref(&q.call, 0).0, true);
            Vec::new()
        },
        Key::Text(c) => {
            let n: usize = c.parse().ok().filter(|n| (1..=9).contains(n))?;
            let multiple = q.current().is_some_and(|x| x.multiple);
            let pick = DockIntent::ToggleOption(option_ref(&q.call, n - 1));
            if multiple {
                vec![pick]
            } else {
                vec![pick, DockIntent::Answer(call)]
            }
        },
        _ => return None,
    })
}

fn notice_intent(n: &DockNotice, ev: &KeyEvent) -> Option<DockIntent> {
    if ev.key != Key::Enter {
        return None;
    }
    Some(match n.kind() {
        NoticeKind::SignInExpired => DockIntent::SignIn,
        kind => DockIntent::Retry(kind),
    })
}

// Why: a notice or a review lowers at any size so the person keeps
// writing; anything else lowers only as the Compact sheet does.
fn lowers(head: &DockRequest, size: SizeClass) -> bool {
    size.is_compact() || matches!(head, DockRequest::Notice(_) | DockRequest::Review(_))
}

fn queue_intent(ev: &KeyEvent) -> Option<DockIntent> {
    match &ev.key {
        Key::Text(c) if c == "[" => Some(DockIntent::Previous),
        Key::Text(c) if c == "]" => Some(DockIntent::Next),
        _ if letter(ev, "e") => Some(DockIntent::ToggleExpand),
        _ => None,
    }
}

pub(super) fn intent_for(
    dock: &DockState,
    ev: &KeyEvent,
    size: SizeClass,
    tx: &mut Tx,
) -> Option<Vec<DockIntent>> {
    let head = dock.head()?;
    if modded(ev) {
        return None;
    }
    let call = head.row();
    let own = match head {
        DockRequest::Approval(a) => approval_intent(a, call, ev).map(|i| vec![i]),
        DockRequest::Question(q) => question_intents(q, call, ev, tx),
        DockRequest::Review(_) if ev.key == Key::Enter => Some(vec![DockIntent::Restore(call)]),
        DockRequest::Review(_) => None,
        DockRequest::Notice(n) => notice_intent(n, ev).map(|i| vec![i]),
    };
    if own.is_some() {
        return own;
    }
    if let Some(step) = queue_intent(ev) {
        return Some(vec![step]);
    }
    let lowered = dock.is_lowered();
    (ev.key == Key::Escape && lowers(head, size) && !lowered).then(|| vec![DockIntent::Collapse])
}

pub(super) fn on_key<S: 'static>(
    host: DockHost<S>,
    size: SizeClass,
    state: &mut S,
    ev: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let Some(intents) = intent_for((host.state)(state), ev, size, tx) else {
        return false;
    };
    for intent in intents {
        (host.send)(state, intent);
    }
    let dock = (host.state)(state);
    let asking = dock.requests().iter().any(|r| !r.in_flight());
    let strip = dock.is_lowered() && dock.head().is_some_and(super::view::lowers_to_strip);
    if !asking || strip {
        tx.focus_when_shown(INPUT_KEY, true);
    }
    true
}
