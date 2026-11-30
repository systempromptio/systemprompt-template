//! The permission request at Regular and Wide: a glass widget over the
//! conversation, pinned above the composer. A warning glyph and its title,
//! the reason the call gives, the exact path or command in mono, and on one
//! row at the trailing edge Deny (quiet), Allow always and Allow once (the
//! one filled action). Allow always asks again, naming the exact root,
//! before it grants it. Its buttons send the transcript card's intents
//! through the host's card handler, so keys and answers are the card's.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::TRIANGLE_ALERT;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, Tx, col, icon, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::{DockHost, strings};
use crate::composer::INPUT_KEY;
use crate::look;
use crate::pickers::glass::glass;
use crate::transcript::{ApprovalPhase, PendingApproval, RowRef, TranscriptIntent, explain};

// Why: the card's own key scheme (docks/keys.rs), named in each tooltip.
const APPROVE_KEYS: &str = "Mod+Enter";
const DENY_KEYS: &str = "Mod+Backspace";
const ALWAYS_KEYS: &str = "A";

// Why: one answer button's key, words, accessible name, keys, look, the
// intent it sends, and whether an answer is already in flight.
struct Answer {
    key: String,
    label: &'static str,
    name: String,
    keys: Option<&'static str>,
    kind: ButtonKind,
    intent: TranscriptIntent,
    busy: bool,
}

fn ask(call: &str, make: fn(RowRef) -> TranscriptIntent) -> TranscriptIntent {
    make(RowRef(call.to_owned()))
}

// Why: an answer in flight disables every button and names itself on the
// one pressed, with no spinner (N1); Deny and Allow once hand focus on to
// the composer, since the widget leaves once the answer lands.
fn button<S: 'static>(t: &Tokens, size: SizeClass, a: Answer, host: DockHost<S>) -> El {
    let send = host.card;
    let busy = a.busy;
    let intent = a.intent;
    let again = intent.clone();
    let hands_on = !matches!(intent, TranscriptIntent::AlwaysAllow(_));
    let b = ButtonProps::new(a.key, a.label)
        .kind(a.kind)
        .disabled(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(look::control_height(t, size))
        .label(a.name);
    let b = if busy || !hands_on {
        b
    } else {
        b.on_press_tx(move |s: &mut S, tx: &mut Tx| {
            send(s, again.clone());
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        })
    };
    look::tip(b, a.label, a.keys)
}

fn actions<S: 'static>(t: &Tokens, size: SizeClass, a: &PendingApproval, host: DockHost<S>) -> El {
    let call = a.call.as_str();
    let title = a.request.title.trim();
    let busy = a.phase.in_flight();
    let deny = Answer {
        key: format!("deny-{call}"),
        label: if matches!(a.phase, ApprovalPhase::Denying) {
            strings::DENYING
        } else {
            strings::DENY
        },
        name: strings::deny_named(title),
        keys: Some(DENY_KEYS),
        kind: ButtonKind::Ghost,
        intent: ask(call, TranscriptIntent::Deny),
        busy,
    };
    let always = a.root().map(|_| Answer {
        key: format!("approval-always-{call}"),
        label: strings::ALLOW_ALWAYS,
        name: strings::ALWAYS_NAMED.to_owned(),
        keys: Some(ALWAYS_KEYS),
        kind: ButtonKind::Secondary,
        intent: ask(call, TranscriptIntent::AlwaysAllow),
        busy,
    });
    let once = Answer {
        key: format!("approve-{call}"),
        // Why: the label holds while the answer is in flight (the busy
        // state says so), so the row does not shift under the pointer.
        label: strings::ALLOW_ONCE,
        name: strings::allow_named(title),
        keys: Some(APPROVE_KEYS),
        kind: ButtonKind::Primary,
        intent: ask(call, TranscriptIntent::Approve),
        busy,
    };
    row()
        .key("approval-actions")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .justify_end()
        .child(button(t, size, deny, host))
        .children(always.map(|x| button(t, size, x, host)))
        .child(button(t, size, once, host))
}

// Why: Allow always names the exact root it grants before it grants it.
fn widen<S: 'static>(t: &Tokens, size: SizeClass, a: &PendingApproval, host: DockHost<S>) -> El {
    let call = a.call.as_str();
    let busy = matches!(a.phase, ApprovalPhase::ApprovingAlways);
    let root = a.root().unwrap_or_default();
    let cancel = Answer {
        key: format!("cancel-always-{call}"),
        label: strings::CANCEL,
        name: strings::CANCEL.to_owned(),
        keys: None,
        kind: ButtonKind::Ghost,
        intent: ask(call, TranscriptIntent::CancelAlways),
        busy,
    };
    let confirm = Answer {
        key: format!("approve-always-{call}"),
        label: strings::ALLOW_ALWAYS,
        name: strings::always_named(&root),
        keys: Some(APPROVE_KEYS),
        kind: ButtonKind::Primary,
        intent: ask(call, TranscriptIntent::ApproveAlways),
        busy,
    };
    col()
        .key("always-confirm")
        .role("group")
        .label(strings::ALLOW_ALWAYS)
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::body(t, size, strings::widens(&a.request.permission))
                .key("always-question")
                .wrap()
                .w_full(),
        )
        .child(mono(t, size, "always-root", root))
        .child(
            row()
                .key("always-actions")
                .w_full()
                .gap(t.layout.space.sm)
                .justify_end()
                .child(button(t, size, cancel, host))
                .child(button(t, size, confirm, host)),
        )
}

fn mono(t: &Tokens, size: SizeClass, key: &str, words: String) -> El {
    let s = &t.layout.space;
    text(words)
        .key(key.to_owned())
        .font(TextRole::Mono.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
        .px(s.sm)
        .py(s.xs)
        .radius(t.kit.radius.sm)
        .fill(look::quiet_fill(t))
}

fn head(t: &Tokens, size: SizeClass, a: &PendingApproval) -> El {
    let k = &t.kit;
    row()
        .key("approval-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(
            icon(&TRIANGLE_ALERT, t.icons.sm)
                .color(k.c.warning.icon)
                .a11y_hidden(),
        )
        .child(
            text(strings::PERMISSION_TITLE)
                .key("approval-heading")
                .role("heading")
                .level(3)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .grow(1.0),
        )
        .children(
            a.facts.agent.as_ref().map(|agent| {
                typography::meta(t, size, strings::asked_by(agent)).key("approval-agent")
            }),
        )
}

fn status(t: &Tokens, size: SizeClass, phase: &ApprovalPhase) -> Option<El> {
    let words = match phase {
        ApprovalPhase::Queued(_) => strings::QUEUED,
        ApprovalPhase::Approving | ApprovalPhase::Denying | ApprovalPhase::ApprovingAlways => {
            strings::SENDING
        },
        ApprovalPhase::Refused { cause } => {
            return Some(
                InlineNotice::new("approval-refused", explain(cause, strings::NEXT_APPROVAL))
                    .size_class(size)
                    .build(t),
            );
        },
        _ => return None,
    };
    Some(
        typography::meta(t, size, words)
            .key("approval-sending")
            .role("status")
            .live_region(LiveRegion::Polite),
    )
}

// Why: `lines` are what the dock adds above (the count, the offline line)
// and below (the queue) the request, inside the one glass surface.
pub(super) fn approval_widget<S: 'static>(
    t: &Tokens,
    a: &PendingApproval,
    size: SizeClass,
    host: DockHost<S>,
    lines: (Vec<El>, Vec<El>),
) -> El {
    let s = &t.layout.space;
    let (top, foot) = lines;
    let answer = match a.phase {
        ApprovalPhase::ConfirmingAlways | ApprovalPhase::ApprovingAlways => widen(t, size, a, host),
        _ => actions(t, size, a, host),
    };
    let patterns = (!a.request.patterns.is_empty())
        .then(|| mono(t, size, "approval-patterns", a.request.patterns.join("\n")));
    let body = col()
        .key(format!("approval-card-{}", a.call))
        .role("group")
        .label(strings::PERMISSION_TITLE)
        .w_full()
        .padding(s.md)
        .gap(s.sm)
        .busy(a.phase.in_flight())
        .children(top)
        .child(head(t, size, a))
        .child(
            typography::body(t, size, a.request.title.trim().to_owned())
                .key("approval-title")
                .wrap()
                .w_full(),
        )
        .children(patterns)
        .children(status(t, size, &a.phase))
        .child(answer)
        .children(foot);
    surface::shape(
        t,
        glass(t, body, Elevation::Raised),
        Elevation::Overlay,
        Notch::Large,
    )
}
