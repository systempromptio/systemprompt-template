//! One day of the session list: its label, which sticks while its rows
//! scroll under it, and its rows set in from the panel's edges.

use systemprompt_screens::sidebar::DayBucket;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Shadow, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{SizeClass, strings};
use super::leaf_inset;

pub(super) fn section(t: &Tokens, size: SizeClass, day: DayBucket, rows: Vec<El>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let label = strings::day(day);
    let header = row()
        .key(format!("day-{day:?}"))
        .role("heading")
        .level(3)
        .label(label)
        .w_full()
        .pl(leaf_inset(t))
        .pt(s.sm)
        .pb(s.xxs)
        .fill(k.c.layer_01)
        .sticky_top(s.none)
        .stuck_shadow(Shadow {
            y: t.layout.hairline,
            color: k.c.border_muted,
            ..Shadow::default()
        })
        .child(
            text(label)
                .key("label")
                .font(TextRole::Caption.style(t, size))
                .color(k.c.text_muted)
                .truncate()
                .a11y_hidden(),
        );
    // Why: the label spans the panel so its fill covers rows scrolling under
    // it; the rows sit in from the panel's edges so their fills read as
    // pills on the panel.
    col()
        .key(format!("section-{day:?}"))
        .w_full()
        .child(header)
        .child(col().key("rows").w_full().px(s.xs).children(rows))
}
