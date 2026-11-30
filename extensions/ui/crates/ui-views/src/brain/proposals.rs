//! The review queue: each proposal a card saying what will be remembered,
//! what kind of change it is and where it came from, with Accept and
//! Reject on a button and on one key. A decision is drawn in flight at
//! once (the chosen button busy with the kit's spinner in a neutral box, the
//! other stepping aside); on success the host
//! drops the card and the queue closes over it on the reflow token while the
//! count rolls; on refusal the card stays, says why and offers both again.
//! A decision plays [`DECIDE_HAPTIC`], and the host plays
//! [`settled_haptic`] when the answer lands. Only the first card's Accept
//! takes the accent fill: one primary action on the page.

use systemprompt_harness::client::screen::brain::{Decision, DecisionOutcome};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::shortcut::Keycaps;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Haptic, HapticOutcome, Key, KeyEvent, LiveRegion, col, row,
};
use systemprompt_ui_components::theme::rune_kit::RollingText;
use systemprompt_ui_components::typography::{self, TextRole};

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
    // Why: the card whose Accept is the page's one primary: the first one
    // still waiting, so a decision in flight hands the fill to the next.
    let waiting = cards.iter().find(|c| queue.pending_on(&c.id).is_none());
    let head = row()
        .key("queue-head")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(typography::section_title(t, size, strings::PROPOSALS).level(2))
        .child(
            RollingText::new("queue-count", cards.len().to_string())
                .font(look::tabular(TextRole::Meta.style(t, size)))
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
        .children(cards.iter().map(|card| {
            let lead = waiting.is_some_and(|w| w.id == card.id);
            motion::reflow(t, one(t, queue, (card, lead), size, send))
        }));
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
    (card, first): (&ProposalCard, bool),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let pending = queue.pending_on(&card.id);
    let refused = queue.refused_on(&card.id);
    let mut body = col()
        .w_full()
        .gap(s.xxs)
        .child(typography::caption(t, size, strings::WILL_REMEMBER).a11y_hidden())
        .child(
            typography::body(t, size, card.remember.clone())
                .wrap()
                .a11y_hidden(),
        )
        .child(
            typography::meta(
                t,
                size,
                strings::from(&card.source, &ago_words(card.when.ago_ms)),
            )
            .wrap()
            .a11y_hidden(),
        );
    if let Some((_, failure)) = refused {
        body = body.child(
            Callout::new(
                "refused",
                CalloutTone::Danger,
                strings::REFUSED_TITLE,
                strings::failure(failure),
            )
            .next_step(strings::NEXT_REFUSED)
            .size_class(size)
            .build(t),
        );
    }
    body = body.child(actions(t, (&card.id, first), pending, size, send));
    let id = card.id.clone();
    let held = pending.is_some();
    Surface::new(proposal_key(card.id.as_str()))
        .notch(Notch::Small)
        .child(body)
        .build(t)
        .w_full()
        .role("listitem")
        .label(strings::named(&card.kind, &card.remember))
        .description(strings::from(&card.source, &card.when.absolute))
        .busy(held)
        .focusable(true)
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        )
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
        })
}

fn intent(decision: Decision, id: RowRef) -> BrainIntent {
    match decision {
        Decision::Approve => BrainIntent::Accept(id),
        Decision::Reject => BrainIntent::Reject(id),
    }
}

fn actions<S: 'static>(
    t: &Tokens,
    (id, first): (&RowRef, bool),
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
        let mut pair = row().gap(s.xs).center_y().child(el);
        if !size.is_compact() {
            pair = pair.child(Keycaps::new(keys).build(t).key(format!("keys-{keys}")));
        }
        pair
    };
    // Why: the page's one filled action is the first card's Accept while it
    // waits; in flight it turns neutral with the spinner, and every other
    // card's Accept is secondary.
    let accept = if first && pending.is_none() {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let mut bar = row().key("decide").w_full().gap(s.sm).center_y();
    if pending.is_none() || pending == Some(Decision::Approve) {
        bar = bar.child(button(Decision::Approve, accept, ACCEPT_KEY));
    }
    if pending.is_none() || pending == Some(Decision::Reject) {
        bar = bar.child(button(Decision::Reject, ButtonKind::Secondary, REJECT_KEY));
    }
    bar
}
