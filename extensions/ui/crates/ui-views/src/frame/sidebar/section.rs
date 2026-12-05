//! One day of the session list: its label, which sticks while its rows
//! scroll under it, and its rows set in from the panel's edges.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Shadow, col, row, text};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_screens::sidebar::DayBucket;

use super::super::{SizeClass, strings};
use super::leaf_inset;

// Why: the toolkit's leading when a style leaves its line height at 0.
const DEFAULT_LEADING: f32 = 1.25;

// Why: the sticky day label's drawn height (its caption line and the pads
// above and below it), so the list can reserve whole rows under it.
pub(super) fn label_height(t: &Tokens, size: SizeClass) -> f32 {
    let s = &t.layout.space;
    let font = TextRole::Caption.style(t, size);
    let line = if font.line_height > s.none {
        font.line_height
    } else {
        font.size * DEFAULT_LEADING
    };
    line + s.sm + s.xxs
}

pub(super) fn section(
    t: &Tokens,
    size: SizeClass,
    day: DayBucket,
    rows: Vec<El>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let label = strings::day(locale, day);
    let header = row()
        .key(format!("day-{day:?}"))
        .role("heading")
        .level(3)
        .label(label)
        .w_full()
        .pl(leaf_inset(t) - s.xs)
        .pt(s.sm)
        .pb(s.xxs)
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
    // Why: the label is chrome like the sidebar under it, on the same
    // material rather than an opaque panel fill.
    let header = surface::material(t, header, Material::Chrome);
    // Why: the label and the rows share one inset from the panel's edges,
    // so the label's fill covers the rows scrolling under it and ends where
    // they do, inside the sidebar and clear of its trailing hairline.
    col()
        .key(format!("section-{day:?}"))
        .w_full()
        .px(s.xs)
        .child(header)
        .child(col().key("rows").w_full().children(rows))
}
