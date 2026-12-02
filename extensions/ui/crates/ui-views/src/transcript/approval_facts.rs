//! The facts an approval's answer rests on (the rule, what Approve grants,
//! when the request lapses) and, once settled, when it was decided.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::approval_model::ApprovalFacts;
use super::clock;
use super::strings::{self, TranscriptWords as W};
use systemprompt_ui_components::locale::{Catalogue, Locale};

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

pub(super) fn facts(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    held: &ApprovalFacts,
    settled: bool,
) -> El {
    let mut el = col()
        .key("approval-facts")
        .w_full()
        .gap(t.layout.space.xxs)
        .py(t.layout.space.xxs);
    if let Some(rule) = &held.rule {
        el = el.child(fact(
            t,
            size,
            "fact-rule",
            W::FactRule.text(l),
            Value {
                text: rule.clone(),
                mono: false,
            },
        ));
    }
    // Why: a settled request shows when it was decided, not what Approve
    // grants or when it lapses.
    if settled {
        if let Some(at) = held.decided_at_ms {
            el = el.child(fact(
                t,
                size,
                "fact-decided",
                W::FactDecided.text(l),
                Value {
                    text: clock::absolute(l, at),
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
        W::FactGrant.text(l),
        Value {
            text: W::GrantOnce.text(l).to_owned(),
            mono: false,
        },
    ));
    if let Some(ms) = held.lapses_in_ms {
        el = el.child(fact(
            t,
            size,
            "fact-lapses",
            W::FactLapses.text(l),
            Value {
                text: strings::lapses(l, ms),
                mono: false,
            },
        ));
    }
    el
}
