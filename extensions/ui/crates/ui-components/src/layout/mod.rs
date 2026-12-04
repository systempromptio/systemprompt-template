//! Structural pieces that are more than spacing: a section header above a
//! group of rows, and a divider with an optional centred label.

use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, row, text};
use crate::theme::rune_kit::Divider as KitDivider;

pub const fn hairline(t: &Tokens) -> f32 {
    t.layout.hairline
}

#[must_use]
pub const fn edge(t: &Tokens) -> f32 {
    t.layout.edge
}

#[must_use]
pub fn hairline_rule(t: &Tokens, key: impl Into<String>) -> El {
    el().key(key)
        .w_full()
        .h(hairline(t))
        .fill(t.kit.c.border_muted)
        .a11y_hidden()
}

#[must_use]
pub fn hairline_frame(t: &Tokens, el: El) -> El {
    el.border(hairline(t), t.kit.c.border_base)
}

#[must_use]
pub fn edge_rule(t: &Tokens, key: impl Into<String>) -> El {
    el().key(key)
        .w_full()
        .h(edge(t))
        .fill(t.kit.c.border_muted)
        .a11y_hidden()
}

crate::opaque_debug!(SectionHeader);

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
            .pr(s.md)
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
#[derive(Debug)]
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
