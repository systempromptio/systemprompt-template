//! The proposals awaiting a decision, with labelled Accept and Reject.

use systemprompt_screens::brain::{Decision, DecisionOutcome};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Haptic, HapticOutcome, Key, KeyEvent, LiveRegion, col, row,
};
use systemprompt_ui_components::typography;

use super::bindings::{ACCEPT_KEY, REJECT_KEY};
use super::cards::small;
use super::model::{MemoryProposal, ProposalQueue};
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;
use crate::transcript::{RowRef, explain};

pub const QUEUE_KEY: &str = "brain-queue";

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

const fn intent(decision: Decision, id: RowRef) -> BrainIntent {
    match decision {
        Decision::Approve => BrainIntent::Accept(id),
        Decision::Reject => BrainIntent::Reject(id),
    }
}

pub(super) fn queue<S: 'static>(
    t: &Tokens,
    queue: &ProposalQueue,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let cards = queue.decidable();
    let result = queue.outcome.as_ref().map(|(_, outcome)| match outcome {
        DecisionOutcome::Done(decision) => strings::decided(locale, *decision).to_owned(),
        DecisionOutcome::Failed(_, failure) => explain(
            strings::failure(locale, *failure),
            W::NextRefused.text(locale),
        ),
    });
    col()
        .key(QUEUE_KEY)
        .role("list")
        .label(W::Proposals.text(locale))
        .description(strings::pending(locale, cards.len()))
        .w_full()
        .focus_group()
        .child(
            col()
                .key("queue-result")
                .role("status")
                .label(result.unwrap_or_default())
                .live_region(LiveRegion::Polite),
        )
        .children(
            cards
                .into_iter()
                .map(|card| one(t, queue, card, (size, locale), send)),
        )
}

fn decide<S: 'static>(
    t: &Tokens,
    id: &RowRef,
    pending: Option<Decision>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let button = |decision: Decision, key: &str, kind: ButtonKind| {
        let busy = pending == Some(decision);
        let label = if busy {
            strings::deciding(locale, decision)
        } else {
            strings::decision(locale, decision)
        };
        small(
            t,
            (key, label, kind),
            (pending.is_some(), busy),
            size,
            (send, intent(decision, id.clone())),
        )
    };
    row()
        .key("decide")
        .gap(t.layout.space.xs)
        .center_y()
        .child(button(Decision::Approve, "accept", ButtonKind::Secondary))
        .child(button(Decision::Reject, "reject", ButtonKind::Ghost))
}

fn one<S: 'static>(
    t: &Tokens,
    queue: &ProposalQueue,
    card: &MemoryProposal,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let pending = queue.pending_on(&card.id);
    let ago = ago_words(locale, card.when.ago_ms);
    let mut item = col()
        .key(proposal_key(card.id.as_str()))
        .role("listitem")
        .label(strings::named(locale, &card.kind, &card.remember))
        .description(strings::accepting(locale, card.change))
        .w_full()
        .busy(pending.is_some())
        .child(
            ListRow::new("proposal-row", card.remember.clone())
                .subtitle(strings::from(locale, &card.source, &ago))
                .trailing(decide(t, &card.id, pending, (size, locale), send))
                .tall()
                .size_class(size)
                .build(t),
        )
        .child(
            typography::meta(t, size, strings::accepting(locale, card.change))
                .key("accepting")
                .px(s.md)
                .wrap(),
        );
    if let Some((_, failure)) = queue.refused_on(&card.id) {
        item = item.child(
            Callout::new(
                "refused",
                CalloutTone::Danger,
                W::RefusedTitle.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(W::NextRefused.text(locale))
            .size_class(size)
            .build(t),
        );
    }
    let id = card.id.clone();
    let held = pending.is_some();
    item.focusable(true)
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
