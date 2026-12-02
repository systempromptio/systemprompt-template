//! The two line shapes the preview and the Brain's fact share: a name
//! beside its value, and one dated line of a history.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

use crate::look;

// Why: a name and its value in two columns; the value takes the rest and
// wraps.
pub(crate) fn pair(t: &Tokens, key: String, (name, value): (&str, &str), size: SizeClass) -> El {
    row()
        .key(key)
        .w_full()
        .gap(t.layout.space.sm)
        .child(typography::meta(t, size, name).w_frac(NAME_SHARE))
        .child(typography::body(t, size, value).grow(1.0).wrap())
}

// Why: the name column's share of a pair's row.
const NAME_SHARE: f32 = 0.35;

// Why: one dated line of a history: the change, who made it (giving way
// in a narrow pane) and when, relative; the label carries the absolute.
pub(crate) fn dated(
    t: &Tokens,
    key: String,
    label: String,
    (change, by, ago): (&str, &str, String),
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let meta = look::tabular(TextRole::Meta.style(t, size));
    row()
        .key(key)
        .role("listitem")
        .label(label)
        .w_full()
        .py(s.xxs)
        .gap(s.sm)
        .child(typography::body(t, size, change).a11y_hidden())
        .child(el().grow(1.0))
        .child(
            typography::meta(t, size, by)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            text(ago)
                .font(meta)
                .color(TextRole::Meta.ink(t))
                .a11y_hidden(),
        )
}
