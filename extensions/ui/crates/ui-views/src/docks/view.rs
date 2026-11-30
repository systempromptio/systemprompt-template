//! Where the docks sit and how they move: the head request on the overlay
//! surface in the reading column, right above the composer, rising from the
//! composer's top edge on the overlay token; the requests behind it listed
//! under a count, moving up on the reflow token as the head resolves. At
//! Compact the dock is a sheet with a grabber and 44 pt targets, above the
//! composer and so above the keyboard. The head takes Enter, Escape, A and
//! digits; once nothing else asks, focus goes back to the composer.

use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Key, KeyEvent, LiveRegion, Spring, Transition, Tx, col, el, text,
};

use super::approval::approval_dock;
use super::question::question_dock;
use super::{DockHost, DockIntent, DockRequest, DockState, option_ref, strings};
use crate::composer::INPUT_KEY;
use crate::frame::over_travel;
use crate::transcript::{CardFrame, RowRef, approval_card_in};

pub const DOCK_KEY: &str = "dock";
// Why: the element the host focuses (`Tx::focus_when_shown`) when a request
// arrives, so Enter and Escape answer it with no pointer.
pub const DOCK_FOCUS: &str = "dock-region";
// Why: the composer's draft field, where focus returns once nothing waits.
// Why: how many waiting requests are named under the count.
const NAMED: usize = 3;
// Why: about the height of an approval dock, in the theme's tall rows: the
// travel the stack's spring is timed for.
const TRAVEL_ROWS: f32 = 8.0;

// Why: the head enters from below by the space scale's small step and fades,
// both on the overlay token, so it reads as rising out of the composer's
// top edge; Rune drops the travel under reduced motion and keeps the fade.
fn rise(t: &Tokens, el: El) -> El {
    let spring = t.motion.overlay;
    el.transition(
        Transition::offset(t.layout.space.none, t.layout.space.sm).combined(Transition::opacity()),
    )
    .token_motion(spring)
    .transition_motion(spring, spring)
}

// Why: the dock moves the composer by about its own height, so its spring
// stretches over that travel as the frame's panes do.
fn dock_spring(t: &Tokens, spring: Spring) -> Spring {
    over_travel(t, spring, t.layout.row_tall * TRAVEL_ROWS)
}

fn title(request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(a) => a.request.title.trim().to_owned(),
        DockRequest::Question(q) => q
            .current()
            .map(|x| x.question.trim().to_owned())
            .unwrap_or_default(),
    }
}

fn announce(request: &DockRequest) -> String {
    match request {
        DockRequest::Approval(_) => strings::announce_approval(&title(request)),
        DockRequest::Question(_) => strings::announce_question(&title(request)),
    }
}

fn queue(t: &Tokens, state: &DockState) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    col()
        .key("dock-queue")
        .role("list")
        .label(strings::WAITING)
        .w_full()
        .gap(s.xxs)
        .token_motion(t.motion.reflow)
        .child(motion::reflow(
            t,
            text(strings::waiting(state.waiting()))
                .key("dock-queue-count")
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        ))
        .children(state.requests.iter().skip(1).take(NAMED).map(|r| {
            motion::reflow(
                t,
                text(strings::then(&title(r)))
                    .key(format!("dock-next-{}", r.call()))
                    .role("listitem")
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .truncate()
                    .w_full(),
            )
        }))
}

fn grabber(t: &Tokens) -> El {
    let s = &t.layout.space;
    col().w_full().center().a11y_hidden().child(
        el().key("dock-grabber")
            .label(strings::GRABBER)
            .w(s.xl)
            .h(s.xxs)
            .radius(t.layout.radius_full)
            .fill(t.kit.c.border_base),
    )
}

// Why: what a key does to the head request. Enter and Escape are its yes
// and no (or confirm and cancel while widening), A opens widening, a digit
// picks an option and Down walks into the options.
fn intent_for(dock: &DockState, ev: &KeyEvent, tx: &mut Tx) -> Option<Vec<DockIntent>> {
    let head = dock.head()?;
    let call = RowRef(head.call().to_owned());
    if ev.mods.alt || ((ev.mods.cmd || ev.mods.ctrl) && ev.key != Key::Enter) {
        return None;
    }
    let intents = match (head, &ev.key) {
        (DockRequest::Approval(a), Key::Enter) if dock.is_widening(&a.call) => {
            vec![DockIntent::ConfirmWiden(call)]
        },
        (DockRequest::Approval(a), Key::Escape) if dock.is_widening(&a.call) => {
            vec![DockIntent::CancelWiden(call)]
        },
        (DockRequest::Approval(_), Key::Enter) => vec![DockIntent::Approve(call)],
        (DockRequest::Approval(_), Key::Escape) => vec![DockIntent::Deny(call)],
        (DockRequest::Approval(_), Key::Text(c)) if c.eq_ignore_ascii_case("a") => {
            vec![DockIntent::Widen(call)]
        },
        (DockRequest::Question(_), Key::Escape) => vec![DockIntent::Dismiss(call)],
        (DockRequest::Question(_), Key::Enter) => vec![DockIntent::Answer(call)],
        (DockRequest::Question(q), Key::Down) => {
            tx.focus(option_ref(&q.call, 0).0, true);
            return Some(Vec::new());
        },
        (DockRequest::Question(q), Key::Text(c)) => {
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
    };
    Some(intents)
}

fn on_key<S: 'static>(host: DockHost<S>, state: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(intents) = intent_for((host.state)(state), ev, tx) else {
        return false;
    };
    for intent in intents {
        (host.send)(state, intent);
    }
    let dock = (host.state)(state);
    let asking = dock.requests.iter().any(|r| !r.in_flight());
    if dock.head().is_some_and(DockRequest::in_flight) && !asking {
        tx.focus_when_shown(INPUT_KEY, true);
    }
    true
}

// Why: the docks above the composer, or nothing when nothing waits.
// `offline` keeps the request answerable and says the answer waits for
// the connection.
pub fn dock<S: 'static>(
    t: &Tokens,
    state: &DockState,
    size: SizeClass,
    host: DockHost<S>,
    offline: bool,
) -> Option<El> {
    let head = state.head()?;
    let s = &t.layout.space;
    let mut inner = col()
        .key(format!("dock-head-{}", head.call()))
        .role("group")
        .label(announce(head))
        .live_region(LiveRegion::Assertive)
        .w_full()
        .gap(s.sm);
    if size.is_compact() {
        inner = inner.child(grabber(t));
    }
    if offline {
        inner = inner.child(
            Banner::new("dock-offline", Tone::Warning, strings::OFFLINE)
                .title(strings::OFFLINE_TITLE)
                .build(t),
        );
    }
    let queued = (state.waiting() > 0).then(|| queue(t, state));
    // Why: an approval's dock IS its card's surface (one frame, and one
    // surface flies into the transcript row); a question keeps the dock's.
    let card = match head {
        DockRequest::Approval(a) => {
            let (rule, foot) = approval_dock(t, a, state.is_widening(&a.call), size, host);
            let mut below = vec![foot];
            below.extend(queued);
            let frame = CardFrame {
                elevation: Elevation::Overlay,
                notch: Notch::Large,
                top: vec![inner.child(rule)],
                foot: below,
                widen: false,
            };
            approval_card_in(t, a, size, host.card, frame)
        },
        DockRequest::Question(q) => {
            let inner = inner
                .padding(if size.is_compact() { s.md } else { s.lg })
                .pt(if size.is_compact() { s.xs } else { s.md })
                .fill(surface::fill(t, Elevation::Overlay))
                .child(question_dock(t, q, size, host))
                .children(queued);
            surface::shape(t, inner, Elevation::Overlay, Notch::Large)
        },
    };
    let card = if state.is_arrival(head.call()) && !state.is_returning(head.call()) {
        rise(t, card)
    } else {
        motion::reflow(t, card)
    };
    let root = col()
        .key(DOCK_FOCUS)
        .role("region")
        .label(strings::DOCK)
        .focusable(true)
        .w_full()
        .token_motion(dock_spring(t, t.motion.reflow))
        .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| on_key(host, state, ev, tx))
        .child(card);
    // Why: the frame owns the reading measure and the dock sits in its
    // composer slot, so the dock fills the column it is given.
    Some(col().key(DOCK_KEY).w_full().pt(s.xs).child(root))
}

// Why: the composer slot holds the dock and the composer together, so the
// dock shares the reading column's edges and the composer moves down on
// the reflow token as the dock rises and leaves.
#[must_use]
pub fn with_composer(t: &Tokens, dock: Option<El>, composer: El) -> El {
    col()
        .key("dock-stack")
        .w_full()
        .token_motion(dock_spring(t, t.motion.reflow))
        .children(dock)
        .child(composer)
}
