//! The review queue: each proposal a row saying what will be remembered,
//! what kind of change it is and where it came from, with Accept and Reject
//! as icon buttons (their names and keys in the tooltip) and on one key.
//! A decision is drawn in flight at once (the row says Remembering or
//! Rejecting, both buttons held); on success the host drops the row, which
//! leaves at once; on refusal the row stays, says why and offers both
//! again. A decision plays [`DECIDE_HAPTIC`], and the host plays
//! [`settled_haptic`] when the answer lands.

use systemprompt_harness::client::screen::brain::{Decision, DecisionOutcome};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Haptic, Icon, HapticOutcome, Key, KeyEvent, LiveRegion, col, row,
};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::bindings::{ACCEPT_KEY, REJECT_KEY};
use super::model::{ProposalCard, ProposalQueue};
use super::{BrainIntent, Dispatch, strings};
use crate::drive::{ago_words, touch_target};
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
    let s = &t.layout.space;
    let count = strings::pending(cards.len());
    let head = typography::section_title(t, size, strings::PROPOSALS)
        .key("queue-head")
        .level(2);
    let list = col()
        .key("queue-cards")
        .role("list")
        .label(count.clone())
        .w_full()
        .focus_group()
        .children(cards.iter().map(|card| one(t, queue, card, size, send)));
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
    let s = &t.layout.space;
    let pending = queue.pending_on(&card.id);
    let refused = queue.refused_on(&card.id);
    let mut body = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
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
    if let Some(decision) = pending {
        body = body.child(typography::meta(t, size, strings::deciding(decision)).a11y_hidden());
    }
    let id = card.id.clone();
    let held = pending.is_some();
    row()
        .key(proposal_key(card.id.as_str()))
        .w_full()
        .py(s.xs)
        .gap(s.sm)
        .border_sides(
            [s.none, s.none, hairline(t), s.none],
            t.kit.c.border_muted,
        )
        .child(body)
        .child(actions(t, &card.id, pending, size, send))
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
    id: &RowRef,
    pending: Option<Decision>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let button = |decision: Decision, glyph: &'static Icon, keys: &'static str| {
        let target = id.clone();
        let hit = touch_target(t, size);
        IconButtonProps::new(
            format!("{}-{}", proposal_key(id.as_str()), keys.to_lowercase()),
            glyph,
            strings::decision(decision),
        )
        .kind(IconButtonKind::Ghost)
        .shortcut(keys)
        .disabled(pending.is_some())
        .view(t, move |_: &mut S| {})
        .min_w(hit)
        .min_h(hit)
        .on_press_tx(move |state: &mut S, tx| {
            if pending.is_none() {
                tx.haptic(DECIDE_HAPTIC);
                send(state, intent(decision, target.clone()));
            }
        })
    };
    row()
        .key("decide")
        .gap(t.layout.space.xxs)
        .center_y()
        .child(button(Decision::Approve, &glyphs::CHECK, ACCEPT_KEY))
        .child(button(Decision::Reject, &glyphs::CLOSE, REJECT_KEY))
}
