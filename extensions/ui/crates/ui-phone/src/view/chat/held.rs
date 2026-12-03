//! A call the conversation holds for a decision, drawn inline in the
//! transcript: what wants to run, for which agent, until when, and Allow or
//! Deny where the instance admits approvals on this phone.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::theme::rune::{El, TextStyle, col, row, text};

use super::super::Ctx;
use crate::clock::absolute;
use crate::model::HeldCard;
use crate::state::PhoneState;

pub(super) fn held(c: &Ctx<'_>, s: &PhoneState, card: &HeldCard) -> El {
    let t = c.t;
    let p = &t.phone;
    let sp = &t.layout.space;
    let strong = TextStyle {
        weight: t.headings.title.weight,
        ..t.kit.ty.body
    };
    let mut el = col()
        .key(format!("held-{}", card.id))
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(p.grouped_card)
        .border(t.layout.hairline, p.hairline)
        .radius(t.kit.radius.md)
        .role("group")
        .label(format!(
            "{} is waiting for a decision: {}. Expires {}.",
            card.tool,
            card.summary,
            absolute(card.expires_at)
        ))
        .child(
            row()
                .key("held-head")
                .w_full()
                .gap(sp.xs)
                .center_y()
                .a11y_hidden()
                .child(text(card.tool.clone()).font(strong).color(p.text_strong))
                .child(
                    text(s.chat.agent.clone())
                        .font(t.kit.ty.text_small)
                        .color(p.text_tertiary)
                        .truncate()
                        .shrink(),
                ),
        )
        .child(
            text(card.summary.clone())
                .key("held-summary")
                .font(t.kit.ty.mono)
                .color(p.text_secondary)
                .wrap()
                .a11y_hidden(),
        );
    if s.admitted.approvals {
        el = el.child(held_actions(c, card));
    }
    el
}

fn held_actions(c: &Ctx<'_>, card: &HeldCard) -> El {
    let t = c.t;
    let allow = card.id.clone();
    let deny = card.id.clone();
    row()
        .key("held-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            super::super::touch(
                ButtonProps::new(format!("held-allow-{}", card.id), "Allow")
                    .size(super::super::control(c.size))
                    .kind(ButtonKind::Primary)
                    .view(t, move |s: &mut PhoneState| s.decide(allow.clone(), true)),
                c,
            )
            .grow(1.0),
        )
        .child(
            super::super::touch(
                ButtonProps::new(format!("held-deny-{}", card.id), "Deny")
                    .size(super::super::control(c.size))
                    .kind(ButtonKind::Secondary)
                    .view(t, move |s: &mut PhoneState| s.decide(deny.clone(), false)),
                c,
            )
            .grow(1.0),
        )
}
