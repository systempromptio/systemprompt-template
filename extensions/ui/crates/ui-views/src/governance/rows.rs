//! The rows of the governance detail: a rule in force with its action chip,
//! what it covers and its source; a decision with its outcome and age, and
//! on a denial the rule that refused and Ask for access in place.

use systemprompt_screens::config::Action;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::states::{touch_height, two_line_height};
use super::strings::{self, GovernanceWords as W};
use super::{AppliedRule, Dispatch, GovernanceIntent, GovernorDecision};

#[must_use]
pub const fn action_tone(action: Action) -> ChipTone {
    match action {
        Action::Allow => ChipTone::Success,
        Action::Ask => ChipTone::Warning,
        Action::Deny => ChipTone::Danger,
    }
}

// Why: the chip keeps its own width in a row, so its label never clips
// against the border however narrow the inspector is.
pub fn action_chip(t: &Tokens, key: String, action: Action, words: &str, size: SizeClass) -> El {
    Chip::new(key, words.to_owned())
        .tone(action_tone(action))
        .size_class(size)
        .build(t)
}

pub(super) fn rule_row<S: 'static>(
    t: &Tokens,
    applied: &AppliedRule,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = applied.id.clone();
    let key = format!("rule-{}", id.as_str());
    row()
        .key(key.clone())
        .role("button")
        .label(strings::rule_label(locale, &applied.rule, applied.source))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenRule(id.clone())))
        .child(
            action_chip(
                t,
                format!("{key}-action"),
                applied.rule.action,
                strings::action_in(locale, applied.rule.action),
                size,
            )
            .a11y_hidden(),
        )
        .child(two_lines(
            t,
            size,
            &key,
            strings::scope(locale, &applied.rule),
            strings::source_in(locale, applied.source).to_owned(),
        ))
}

// Why: the inspector is narrow, so what a row is about takes the first line
// whole and its source or age the quieter second line, rather than both
// squeezing one line until the subject truncates to a letter.
fn two_lines(t: &Tokens, size: SizeClass, key: &str, first: String, second: String) -> El {
    let s = &t.layout.space;
    col()
        .key(format!("{key}-words"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .py(s.xxs)
        .a11y_hidden()
        .child(
            typography::body(t, size, first)
                .key(format!("{key}-scope"))
                .truncate(),
        )
        .child(
            typography::meta(t, size, second)
                .key(format!("{key}-source"))
                .truncate(),
        )
}

fn ask<S: 'static>(
    t: &Tokens,
    key: String,
    decision: &GovernorDecision,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let id = decision.id.clone();
    ButtonProps::new(key, strings::word(locale, W::AskAccess))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(state, GovernanceIntent::AskForAccess(id.clone()));
        })
        .min_h(two_line_height(t, size))
}

pub(super) fn decision_row<S: 'static>(
    t: &Tokens,
    d: &GovernorDecision,
    (size, locale): (SizeClass, Locale),
    offer_ask: bool,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let key = format!("decision-{}", d.id.as_str());
    let when = strings::ago_in(locale, d.ago);
    let outcome = strings::decided(locale, d.rule.action);
    let denial = strings::denial(locale, &d.rule, d.source);
    let denied = d.rule.action == Action::Deny;
    // Why: the denial's sentence is read, not pressed, so it wraps whole as
    // a third line in the title's column, starting at the title's edge.
    let words = two_lines(
        t,
        size,
        &key,
        format!("{} {}", d.tool, d.subject),
        when.clone(),
    )
    .children(denied.then(|| {
        typography::meta(t, size, denial.clone())
            .key(format!("{key}-why"))
            .wrap()
            .w_full()
    }));
    let head = row()
        .key(format!("{key}-head"))
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .items_start()
        .child(
            row()
                .min_h(touch_height(t, size))
                .center_y()
                .child(action_chip(
                    t,
                    format!("{key}-action"),
                    d.rule.action,
                    outcome,
                    size,
                )),
        )
        .child(words);
    let id = d.id.clone();
    let el = col()
        .key(key.clone())
        .role("listitem")
        .focusable(true)
        .radius(t.layout.control_radius)
        .hover_fill(t.kit.c.hover)
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenDecision(id.clone())))
        .label(format!("{outcome} {} {}, {when}", d.tool, d.subject))
        .w_full()
        .px(s.md)
        .gap(s.xxs)
        .child(head.a11y_hidden());
    if !denied {
        return el;
    }
    let el = el.description(denial);
    col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(s.xxs)
        .child(el)
        .children(offer_ask.then(|| {
            row()
                .px(s.md)
                .pb(s.xs)
                .child(ask(t, format!("{key}-ask"), d, (size, locale), send))
        }))
}
