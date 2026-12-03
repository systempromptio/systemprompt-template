//! The facts as cards in the kit's card grid, each with what a person can do to
//! it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::{PAGE_MAX, Place as PagePlace, gutter};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::detail::FACT_HEADING_KEY;
use super::facts::{fact_key, status_chip};
use super::model::{BrainPage, FactAction, FactRow, Place};
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;
use crate::drive::states::button;
use crate::look;

pub const CARDS_KEY: &str = "brain-cards";

const CARD_MIN: f32 = 280.0;

pub(super) fn room(t: &Tokens, page: &BrainPage, size: SizeClass) -> f32 {
    if page.place == Place::Pane || size.is_compact() {
        return CARD_MIN;
    }
    (-2.0f32).mul_add(gutter(t, PagePlace::Centre, size), PAGE_MAX)
}

pub(super) fn cards<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (kind, facts): (&str, &[&FactRow]),
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let grid = facts.iter().fold(
        CardGrid::<S>::new(
            format!("{CARDS_KEY}-{kind}"),
            kind.to_owned(),
            room(t, page, size),
            CARD_MIN,
        )
        .locale(locale)
        .size_class(size),
        |grid, fact| {
            grid.card(GridCard {
                id: fact.id.0.clone(),
                label: fact.statement.clone(),
                body: one(t, page, fact, (size, locale), send),
            })
        },
    );
    grid.build(t, &DragState::default())
}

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
            row()
                .key("card-head")
                .w_full()
                .gap(s.xs)
                .center_y()
                .child(status_chip(t, fact, (size, locale)))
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
                ),
        )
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

pub(super) fn small<S: 'static>(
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
            .child(small(
                t,
                ("remove-yes", W::Remove.text(locale), ButtonKind::Danger),
                (false, false),
                size,
                (send, BrainIntent::Remove(fact.id.clone())),
            ))
            .child(small(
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
        out.push(small(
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
        out.push(small(
            t,
            ("pin", pin.text(locale), ButtonKind::Ghost),
            (held, pinning),
            size,
            (send, BrainIntent::TogglePin(fact.id.clone())),
        ));
        let removing = acting == Some(FactAction::Retract);
        let label = if removing { W::Removing } else { W::Remove };
        out.push(small(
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
    let mut card =
        Card::new(fact_key(fact.id.as_str())).child(words(t, fact, (size, locale), send));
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
    if asked {
        for el in asking(t, fact, (size, locale), send) {
            card = card.child(el);
        }
    } else {
        for el in actions(t, fact, acting, (size, locale), send) {
            card = card.action(el);
        }
    }
    card.build(t)
        .role("listitem")
        .label(fact.statement.clone())
        .description(strings::description(
            locale,
            fact.pinned,
            strings::status(locale, fact.status),
            &strings::fact_meta(locale, &fact.kind, &fact.source, &fact.when.absolute),
        ))
        .busy(acting.is_some())
}
