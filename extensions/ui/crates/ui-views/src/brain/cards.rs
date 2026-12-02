//! The facts as cards, as the centre draws them: each card says what the
//! fact is, its kind, its subject, where it came from and when, and carries
//! what a person can do to it where it stands.
//!
//! Confirm and Pin act at once and are drawn in flight until the instance
//! answers. Remove retires the fact for good, so the card asks once more
//! before it is sent. A refusal stays on the card with why. Pressing the
//! card's words opens the fact in the detail.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{self, TextRole};

use super::detail::FACT_HEADING_KEY;
use super::facts::fact_key;
use super::model::{BrainPage, FactAction, FactRow};
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;
use crate::drive::states::button;
use crate::look;

pub const CARDS_KEY: &str = "brain-cards";

// Why: a card holds a sentence or two at the body size without the line
// running long, and three stand side by side in the centre of a laptop.
const CARD_WIDTH: f32 = 320.0;

pub(super) fn cards<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    facts: &[FactRow],
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    row()
        .key(CARDS_KEY)
        .role("list")
        .label(W::Facts.text(locale))
        .w_full()
        .gap(t.layout.space.md)
        .flex_wrap()
        .focus_group()
        .children(
            facts
                .iter()
                .map(|fact| one(t, page, fact, (size, locale), send)),
        )
}

fn head(t: &Tokens, fact: &FactRow, size: SizeClass) -> El {
    let s = &t.layout.space;
    let mut head = row()
        .key("card-head")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(
            Chip::new("kind", fact.kind.clone())
                .size(ChipSize::Sm)
                .size_class(size)
                .build(t),
        )
        .child(
            text(fact.subject.clone())
                .key("subject")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(TextRole::Meta.ink(t))
                .max_lines(1)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        );
    if fact.pinned {
        head = head.child(
            icon(&glyphs::STAR_FILLED, t.icons.sm)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        );
    }
    head
}

// Why: the card's words are its way in: pressing them opens the fact, as a
// row of the list does.
fn words<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let ago = ago_words(locale, fact.when.ago_ms);
    let id = fact.id.clone();
    let body = col()
        .key("card-open")
        .role("button")
        .label(W::OpenFact.text(locale))
        .description(fact.statement.clone())
        .w_full()
        .gap(s.xxs)
        .radius(k.radius.md)
        .child(
            text(fact.statement.clone())
                .key("statement")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .wrap()
                .a11y_hidden(),
        )
        .child(
            text(strings::from(locale, &fact.source, &ago))
                .key("origin")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(TextRole::Meta.ink(t))
                .wrap()
                .a11y_hidden(),
        )
        .focusable(true);
    k.interactive(body)
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        )
        .on_press_tx(move |state: &mut S, tx| {
            send(state, BrainIntent::OpenFact(id.clone()));
            let ring = tx.focus_visible();
            tx.focus_when_shown(FACT_HEADING_KEY, ring);
        })
}

fn act<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (held, busy): (bool, bool),
    size: SizeClass,
    (send, intent): (Dispatch<S>, BrainIntent),
) -> El {
    let props = ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(held && !busy)
        .busy(busy);
    button(t, &props, size, move |state: &mut S| {
        if !held {
            send(state, intent.clone());
        }
    })
}

// Why: Remove retires the fact for good, so the card asks once more and
// Keep is the way out.
fn asking<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    vec![
        typography::meta(t, size, W::RemoveAsk.text(locale))
            .key("remove-ask")
            .wrap(),
        row()
            .key("remove-answer")
            .gap(t.layout.space.xs)
            .child(act(
                t,
                ("remove-yes", W::Remove.text(locale), ButtonKind::Danger),
                (false, false),
                size,
                (send, BrainIntent::Remove(fact.id.clone())),
            ))
            .child(act(
                t,
                ("remove-no", W::Keep.text(locale), ButtonKind::Ghost),
                (false, false),
                size,
                (send, BrainIntent::KeepFact),
            )),
    ]
}

fn actions<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    acting: Option<FactAction>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let held = acting.is_some();
    let mut out = Vec::new();
    if fact.can_confirm {
        let busy = acting == Some(FactAction::Confirm);
        let label = if busy { W::Confirming } else { W::Confirm };
        out.push(act(
            t,
            ("confirm", label.text(locale), ButtonKind::Secondary),
            (held, busy),
            size,
            (send, BrainIntent::Confirm(fact.id.clone())),
        ));
    }
    if fact.can_remove {
        let pin = if fact.pinned { W::Unpin } else { W::Pin };
        let pinning = matches!(acting, Some(FactAction::Pin | FactAction::Unpin));
        out.push(act(
            t,
            ("pin", pin.text(locale), ButtonKind::Ghost),
            (held, pinning),
            size,
            (send, BrainIntent::TogglePin(fact.id.clone())),
        ));
        let removing = acting == Some(FactAction::Retract);
        let label = if removing { W::Removing } else { W::Remove };
        out.push(act(
            t,
            ("remove", label.text(locale), ButtonKind::Ghost),
            (held, removing),
            size,
            (send, BrainIntent::AskRemove(fact.id.clone())),
        ));
    }
    out
}

fn one<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let acting = page.acting_on(&fact.id);
    let mut card = Card::new(fact_key(fact.id.as_str()))
        .child(head(t, fact, size))
        .child(words(t, fact, (size, locale), send));
    if let Some(failure) = page.refused_on(&fact.id) {
        card = card.child(
            Callout::new(
                "refused",
                CalloutTone::Danger,
                W::ChangeRefusedTitle.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(W::NextChangeRefused.text(locale))
            .size_class(size)
            .build(t),
        );
    }
    let asked = page.removing.as_ref() == Some(&fact.id) && acting.is_none();
    let below = if asked {
        asking(t, fact, (size, locale), send)
    } else {
        actions(t, fact, acting, (size, locale), send)
    };
    for el in below {
        card = if asked {
            card.child(el)
        } else {
            card.action(el)
        };
    }
    let ago = fact.when.absolute.clone();
    card.build(t)
        .w(CARD_WIDTH)
        .role("listitem")
        .label(fact.statement.clone())
        .description(strings::description(
            locale,
            fact.pinned,
            &fact.status,
            &strings::fact_meta(locale, &fact.kind, &fact.source, &ago),
        ))
        .busy(acting.is_some())
}
