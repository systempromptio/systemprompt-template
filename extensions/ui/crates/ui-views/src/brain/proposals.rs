//! The review queue: each proposal a card saying what will be remembered,
//! what kind of change it is and where it came from, with Accept and
//! Reject on a button and on one key. A decision is drawn in flight at
//! once (the chosen button busy, the other stepping aside); on success the host
//! drops the card and the queue closes over it on the reflow token while the
//! count rolls; on refusal the card stays, says why and offers both again.
//! A decision plays [`DECIDE_HAPTIC`], and the host plays
//! [`settled_haptic`] when the answer lands.

use systemprompt_harness::client::screen::brain::{Decision, DecisionOutcome};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Haptic, HapticOutcome, Key, KeyEvent, LiveRegion, col, row, text,
};
use systemprompt_ui_components::theme::rune_kit::RollingText;

use super::bindings::{ACCEPT_KEY, REJECT_KEY};
use super::model::{ProposalCard, ProposalQueue};
use super::{BrainIntent, Dispatch, strings};
use crate::drive::{ago_words, touch_target};
use crate::look;
use crate::transcript::{RowRef, explain};

pub const QUEUE_KEY: &str = "brain-queue";

// Why: a decision is a selection: one detent, felt as the press lands.
pub const DECIDE_HAPTIC: Haptic = Haptic::Selection;

#[must_use]
pub const fn settled_haptic(outcome: DecisionOutcome) -> Haptic {
    match outcome {
        DecisionOutcome::Done(_) => Haptic::Notify(HapticOutcome::Success),
        DecisionOutcome::Failed(..) => Haptic::Notify(HapticOutcome::Error),
    }
}

#[must_use]
pub fn proposal_key(id: &str) -> String {
    format!("proposal-{id}")
}

pub(super) fn queue<S: 'static>(
    t: &Tokens,
    queue: &ProposalQueue,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let cards = queue.cards.ready().filter(|cards| !cards.is_empty())?;
    let k = &t.kit;
    let s = &t.layout.space;
    let count = strings::pending(cards.len());
    let head = row()
        .key("queue-head")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            text(strings::PROPOSALS)
                .role("heading")
                .level(2)
                .font(k.ty.ui_medium)
                .color(k.c.text_base),
        )
        .child(
            RollingText::new("queue-count", cards.len().to_string())
                .font(look::tabular(k.ty.small_medium))
                .color(k.c.text_muted)
                .spring(t.motion.control)
                .build(k)
                .a11y_hidden(),
        );
    let list = col()
        .key("queue-cards")
        .role("list")
        .label(count.clone())
        .w_full()
        .gap(s.xs)
        .focus_group()
        .children(
            cards
                .iter()
                .map(|card| motion::reflow(t, one(t, queue, card, size, send))),
        );
    let result = queue.outcome.as_ref().map(|(_, outcome)| match outcome {
        DecisionOutcome::Done(decision) => strings::decided(*decision).to_owned(),
        DecisionOutcome::Failed(_, failure) => {
            explain(strings::failure(*failure), strings::NEXT_REFUSED)
        },
    });
    Some(
        col()
            .key(QUEUE_KEY)
            .role("region")
            .label(strings::PROPOSALS)
            .description(count)
            .w_full()
            .gap(s.xs)
            .child(head)
            .child(
                col()
                    .key("queue-result")
                    .role("status")
                    .label(result.unwrap_or_default())
                    .live_region(LiveRegion::Polite),
            )
            .child(list),
    )
}

fn one<S: 'static>(
    t: &Tokens,
    queue: &ProposalQueue,
    card: &ProposalCard,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let pending = queue.pending_on(&card.id);
    let refused = queue.refused_on(&card.id);
    let mut body = col()
        .w_full()
        .gap(s.xxs)
        .child(
            text(strings::WILL_REMEMBER)
                .font(k.ty.small_medium)
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
        .child(
            text(card.remember.clone())
                .font(k.ty.ui)
                .color(k.c.text_base)
                .wrap()
                .a11y_hidden(),
        )
        .child(
            text(strings::from(&card.source, &ago_words(card.when.ago_ms)))
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap()
                .a11y_hidden(),
        );
    if let Some((_, failure)) = refused {
        body = body.child(
            Banner::new(
                "refused",
                Tone::Danger,
                explain(strings::failure(failure), strings::NEXT_REFUSED),
            )
            .title(strings::REFUSED_TITLE)
            .build(t),
        );
    }
    body = body.child(actions(t, &card.id, pending, size, send));
    let id = card.id.clone();
    let held = pending.is_some();
    let surface = Surface::new(proposal_key(card.id.as_str()))
        .notch(Notch::Small)
        .child(body)
        .build(t)
        .w_full()
        .role("listitem")
        .label(strings::named(&card.kind, &card.remember))
        .description(strings::from(&card.source, &card.when.absolute))
        .busy(held)
        .focusable(true)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_key(move |state: &mut S, ev: &KeyEvent, tx| {
            let decision = match &ev.key {
                Key::Text(c) if c.eq_ignore_ascii_case(ACCEPT_KEY) => Decision::Approve,
                Key::Text(c) if c.eq_ignore_ascii_case(REJECT_KEY) => Decision::Reject,
                _ => return false,
            };
            if !held {
                tx.haptic(DECIDE_HAPTIC);
                send(state, intent(decision, id.clone()));
            }
            true
        });
    if pending == Some(Decision::Approve) {
        // Why: an accepted card reads as remembered while the answer is in
        // flight: the accent rule at its leading edge.
        surface.border_sides([s.none, s.none, s.none, t.icons.stroke], k.c.bg_accent)
    } else {
        surface
    }
}

fn intent(decision: Decision, id: RowRef) -> BrainIntent {
    match decision {
        Decision::Approve => BrainIntent::Accept(id),
        Decision::Reject => BrainIntent::Reject(id),
    }
}

fn actions<S: 'static>(
    t: &Tokens,
    id: &RowRef,
    pending: Option<Decision>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let button = |decision: Decision, kind: ButtonKind, keys: &str| {
        let label = if pending == Some(decision) {
            strings::deciding(decision)
        } else {
            strings::decision(decision)
        };
        let target = id.clone();
        let el = ButtonProps::new(
            format!("{}-{}", proposal_key(id.as_str()), keys.to_lowercase()),
            label,
        )
        .kind(kind)
        .busy(pending == Some(decision))
        .disabled(pending.is_some() && pending != Some(decision))
        .view(t, move |_: &mut S| {})
        .min_h(look::control_height(t, size).max(touch_target(t, size)))
        .on_press_tx(move |state: &mut S, tx| {
            if pending.is_none() {
                tx.haptic(DECIDE_HAPTIC);
                send(state, intent(decision, target.clone()));
            }
        });
        // Why: keycaps teach the one-key decision where there is a keyboard;
        // a phone has none to teach.
        let mut pair = row().gap(s.xxs).center_y().child(el);
        if !size.is_compact() {
            pair = pair.child(look::keycaps(t, format!("keys-{keys}"), keys));
        }
        pair
    };
    let mut bar = row().key("decide").w_full().gap(s.sm).center_y();
    if pending.is_none() || pending == Some(Decision::Approve) {
        bar = bar.child(button(Decision::Approve, ButtonKind::Primary, ACCEPT_KEY));
    }
    if pending.is_none() || pending == Some(Decision::Reject) {
        bar = bar.child(button(Decision::Reject, ButtonKind::Secondary, REJECT_KEY));
    }
    bar
}
