//! The rows of the governance detail: a rule in force with its action chip,
//! what it covers and its source; a decision with its outcome and age, and
//! on a denial the rule that refused and Ask for access in place.

use systemprompt_engine::config::Action;
use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};

use super::states::touch_height;
use super::{AppliedRule, Decision, Dispatch, GovernanceIntent, strings};

const fn tone(action: Action) -> Tone {
    match action {
        Action::Allow => Tone::Success,
        Action::Ask => Tone::Warning,
        Action::Deny => Tone::Danger,
    }
}

fn chip(t: &Tokens, key: String, action: Action, words: &str) -> El {
    Badge::new(words.to_owned())
        .tone(tone(action))
        .pill()
        .build(t)
        .key(key)
}

pub(super) fn rule_row<S: 'static>(
    t: &Tokens,
    applied: &AppliedRule,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = applied.id.clone();
    let key = format!("rule-{}", id.as_str());
    row()
        .key(key.clone())
        .role("button")
        .label(strings::rule_label(&applied.rule, applied.source))
        .focusable(true)
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenRule(id.clone())))
        .child(
            chip(
                t,
                format!("{key}-action"),
                applied.rule.action,
                strings::action_word(applied.rule.action),
            )
            .a11y_hidden(),
        )
        .child(
            text(strings::scope(&applied.rule))
                .key(format!("{key}-scope"))
                .font(k.ty.ui)
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            text(strings::source(applied.source))
                .key(format!("{key}-source"))
                .font(k.ty.small)
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
}

fn ask<S: 'static>(
    t: &Tokens,
    key: String,
    decision: &Decision,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let id = decision.id.clone();
    ButtonProps::new(key, strings::ASK_ACCESS)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(state, GovernanceIntent::AskForAccess(id.clone()));
        })
        .min_h(touch_height(t, size))
}

pub(super) fn decision_row<S: 'static>(
    t: &Tokens,
    d: &Decision,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let key = format!("decision-{}", d.id.as_str());
    let when = strings::ago_words(d.ago);
    let head = row()
        .key(format!("{key}-head"))
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(chip(
            t,
            format!("{key}-action"),
            d.rule.action,
            strings::decided(d.rule.action),
        ))
        .child(
            text(format!("{} {}", d.tool, d.subject))
                .key(format!("{key}-tool"))
                .font(k.ty.ui)
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate(),
        )
        .child(
            text(when.clone())
                .key(format!("{key}-when"))
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    let mut el = col()
        .key(key.clone())
        .role("listitem")
        .label(format!(
            "{} {} {}, {when}",
            strings::decided(d.rule.action),
            d.tool,
            d.subject
        ))
        .w_full()
        .px(s.sm)
        .gap(s.xxs)
        .child(head.a11y_hidden());
    if d.rule.action == Action::Deny {
        el = el
            .description(strings::denial(&d.rule, d.source))
            .child(
                text(strings::denial(&d.rule, d.source))
                    .key(format!("{key}-why"))
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full()
                    .a11y_hidden(),
            )
            .child(
                row()
                    .pb(s.xs)
                    .child(ask(t, format!("{key}-ask"), d, size, send)),
            );
    }
    el
}
