//! Structural pieces that are more than spacing: a section header above a
//! group of rows, and a divider with an optional centred label.

use crate::theme::Tokens;
use crate::theme::rune::{El, col, row, text};
use crate::theme::rune_kit::Divider as KitDivider;

// Why: the theme declares no hairline width; the kit's divider override is
// honoured when a theme sets it, else the icon stroke width is the thinnest
// line the theme names.
pub fn hairline(t: &Tokens) -> f32 {
    t.kit.metrics.divider_thickness.unwrap_or(t.icons.stroke)
}

// Why: The edge of a box (a surface, a secondary button, a keycap): half a
// divider's weight, one device pixel at 2x, so a box reads as outlined
// rather than framed. The theme has no border-width token (listed in the
// hand-off).
#[must_use]
pub fn edge(t: &Tokens) -> f32 {
    hairline(t) / 2.0
}

/// A small heading above a group of rows, with an optional count and a
/// trailing element (an action, say).
pub struct SectionHeader {
    key: String,
    title: String,
    level: u32,
    count: Option<usize>,
    trailing: Option<El>,
}

impl SectionHeader {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            level: 2,
            count: None,
            trailing: None,
        }
    }

    #[must_use]
    pub const fn level(mut self, level: u32) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub const fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    #[must_use]
    pub fn trailing(mut self, element: El) -> Self {
        self.trailing = Some(element);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let mut root = row()
            .key(self.key)
            .w_full()
            .min_h(t.layout.min_hit_target)
            .px(s.md)
            .gap(s.sm)
            .center_y()
            .child(
                text(self.title.clone())
                    .key("title")
                    .role("heading")
                    .level(self.level)
                    .label(self.title)
                    .font(k.ty.small_medium)
                    .color(k.c.text_muted)
                    .truncate(),
            );
        if let Some(count) = self.count {
            root = root.child(
                text(count.to_string())
                    .key("count")
                    .font(k.ty.small)
                    .color(k.c.text_faint),
            );
        }
        root = root.child(col().grow(1.0));
        if let Some(trailing) = self.trailing {
            root = root.child(trailing);
        }
        root
    }
}

/// A rule between groups, horizontal or vertical, with an optional label
/// centred on a horizontal one.
pub struct Divider {
    vertical: bool,
    label: Option<String>,
}

impl Divider {
    pub const fn horizontal() -> Self {
        Self {
            vertical: false,
            label: None,
        }
    }

    pub const fn vertical() -> Self {
        Self {
            vertical: true,
            label: None,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        if self.vertical {
            return KitDivider::vertical().build(k);
        }
        let Some(label) = self.label else {
            return KitDivider::horizontal().build(k);
        };
        let rule = || {
            col()
                .grow(1.0)
                .child(KitDivider::horizontal().build(k).a11y_hidden())
        };
        row()
            .role("separator")
            .label(label.clone())
            .w_full()
            .gap(t.layout.space.md)
            .center_y()
            .child(rule())
            .child(
                text(label)
                    .key("label")
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .a11y_hidden(),
            )
            .child(rule())
    }
}
