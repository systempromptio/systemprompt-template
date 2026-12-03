//! What the tab list and the segmented control share to fit a narrow pane:
//! the compact metrics and the shrink that keeps the strip inside its parent.

use std::borrow::Cow;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::El;
use systemprompt_ui_theme::rune_kit::{Kit, SegmentedMetrics};

// Why: the compact strip is one `space.xxs` under the theme's segmented
// height with `space.xs` side padding, the kit's own small step for a pane
// header; the regular strip keeps the theme's metrics untouched.
pub(crate) fn kit(t: &Tokens, compact: bool) -> Cow<'_, Kit> {
    if !compact {
        return Cow::Borrowed(&t.kit);
    }
    let mut kit = t.kit.clone();
    let base = kit
        .metrics
        .segmented
        .unwrap_or_else(|| SegmentedMetrics::kit(&t.kit));
    kit.metrics.segmented = Some(SegmentedMetrics {
        height: base.height - t.layout.space.xxs,
        padding_x: t.layout.space.xs,
        ..base
    });
    Cow::Owned(kit)
}

// Why: the kit's fit width lays segments in equal `1fr` columns whose
// segments shrink and whose labels truncate, but the strip itself keeps its
// content width; letting the strip shrink hands the columns the pane's width,
// so five long labels share a 320pt pane, each truncated, the selected one
// still drawn in its cell. At a wide width the strip keeps its fitted size.
pub(crate) fn inside_pane(strip: El) -> El {
    strip.shrink()
}
