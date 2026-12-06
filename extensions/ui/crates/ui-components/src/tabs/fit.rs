//! What the tab list and the segmented control share to fit a narrow pane:
//! the compact metrics.

use std::borrow::Cow;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune_kit::{Kit, SegmentedMetrics};

// Why: the compact strip is one `space.xxs` under the theme's segmented
// height with `space.xs` side padding, the kit's own small step for a pane
// header, never under the touch tokens' hit floor (0 on pointer tokens); the
// regular strip keeps the theme's metrics untouched.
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
        height: (base.height - t.layout.space.xxs).max(t.hit_floor + base.inset + base.inset),
        padding_x: t.layout.space.xs,
        ..base
    });
    Cow::Owned(kit)
}
