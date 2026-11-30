//! The facts an approval card's answer rests on (the rule, what Approve
//! grants, when the request lapses) and the settled outcome that replaces
//! the actions once the request is decided, decided elsewhere, timed out or
//! no longer held.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::approval::{ApprovalDecision, ApprovalPhase, PendingApproval};
use super::{clock, strings};
use crate::look;

// Why: a fact's label column, as a share of the card, so the values of
// every fact start on one edge.
const LABEL_SHARE: f32 = 0.34;

// Why: a fact's value and whether it is an exact string (a path, a
// command) set in mono.
struct Value {
    text: String,
    mono: bool,
}

fn fact(t: &Tokens, size: SizeClass, key: &str, label: &str, value: Value) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let font = if value.mono {
        TextRole::Mono
    } else {
        TextRole::Meta
    }
    .style(t, size);
    let value = value.text;
    row()
        .key(key.to_owned())
        .role("text")
        .label(format!("{label}: {value}"))
        .w_full()
        .gap(s.sm)
        .child(
            text(label.to_owned())
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .w_frac(LABEL_SHARE)
                .wrap()
                .a11y_hidden(),
        )
        .child(
            text(value)
                .font(font)
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .wrap()
                .a11y_hidden(),
        )
}

pub fn facts(t: &Tokens, size: SizeClass, approval: &PendingApproval) -> El {
    let mut el = col()
        .key("approval-facts")
        .w_full()
        .gap(t.layout.space.xxs)
        .py(t.layout.space.xxs);
    if let Some(rule) = &approval.facts.rule {
        el = el.child(fact(
            t,
            size,
            "fact-rule",
            strings::FACT_RULE,
            Value {
                text: rule.clone(),
                mono: false,
            },
        ));
    }
    // Why: a settled request shows when it was decided, not what Approve
    // grants or when it lapses.
    if approval.phase.is_settled() {
        if let Some(at) = approval.facts.decided_at_ms {
            el = el.child(fact(
                t,
                size,
                "fact-decided",
                strings::FACT_DECIDED,
                Value {
                    text: clock::absolute(at),
                    mono: false,
                },
            ));
        }
        return el;
    }
    el = el.child(fact(
        t,
        size,
        "fact-grant",
        strings::FACT_GRANT,
        Value {
            text: strings::GRANT_ONCE.to_owned(),
            mono: false,
        },
    ));
    if let Some(ms) = approval.facts.lapses_in_ms {
        el = el.child(fact(
            t,
            size,
            "fact-lapses",
            strings::FACT_LAPSES,
            Value {
                text: strings::lapses(ms),
                mono: false,
            },
        ));
    }
    el
}

// Why: the outcome takes the action row's height, so a card that lands
// decided keeps its size and moves nothing around it.
pub fn outcome(t: &Tokens, phase: &ApprovalPhase, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (tone, glyph, words) = match phase {
        ApprovalPhase::Decided(decision) => (
            tone(*decision),
            glyph(*decision),
            strings::decided(*decision),
        ),
        ApprovalPhase::DecidedElsewhere { decision, by } => (
            tone(*decision),
            glyph(*decision),
            strings::decided_elsewhere(*decision, by.as_deref()),
        ),
        ApprovalPhase::NotFound => (Tone::Neutral, &glyphs::DASH, strings::NOT_FOUND.to_owned()),
        _ => (Tone::Neutral, &glyphs::DASH, strings::TIMED_OUT.to_owned()),
    };
    let ink = if tone == Tone::Neutral {
        k.c.icon_muted
    } else {
        tone.colors(t).fg
    };
    row()
        .key("approval-outcome")
        .role("status")
        .label(words.clone())
        .w_full()
        .min_h(look::control_height(t, size))
        .gap(s.xs)
        .center_y()
        .child(icon(glyph, t.icons.sm).color(ink).a11y_hidden())
        .child(
            text(words)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
}

const fn tone(decision: ApprovalDecision) -> Tone {
    match decision {
        ApprovalDecision::Denied => Tone::Danger,
        _ => Tone::Success,
    }
}

const fn glyph(
    decision: ApprovalDecision,
) -> &'static systemprompt_ui_components::theme::rune::Icon {
    match decision {
        ApprovalDecision::Denied => &glyphs::CIRCLE_X,
        _ => &glyphs::CHECK_SMALL,
    }
}
