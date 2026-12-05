//! A vertical scroll area with the kit's scroll bar, drawn in the theme's
//! scrollbar colours.

use crate::theme::Tokens;
use crate::theme::rune::{El, ScrollSpec, col};
use crate::theme::rune_kit::{ScrollBar, ScrollBarStyle};

crate::opaque_debug!(ScrollArea);

/// A scroll viewport that fills the space its parent gives it, or with
/// `fit` is as tall as its content up to a cap.
pub struct ScrollArea {
    key: String,
    label: Option<String>,
    follow_end: bool,
    fit: Option<f32>,
    children: Vec<El>,
}

impl ScrollArea {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            follow_end: false,
            fit: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    // Why: a transcript or log keeps its newest line in view while the
    // reader is at the bottom.
    #[must_use]
    pub const fn follow_end(mut self) -> Self {
        self.follow_end = true;
        self
    }

    // Why: inside a parent that is as tall as its content there is no
    // space to fill, and a growing viewport collapses to nothing; this one
    // is as tall as its content up to the cap and scrolls past it.
    #[must_use]
    pub const fn fit(mut self, cap: f32) -> Self {
        self.fit = Some(cap);
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let placed = col().key(self.key).w_full();
        let placed = match self.fit {
            Some(cap) => placed.max_h(cap),
            None => placed.grow(1.0).shrink().min_h(t.layout.space.none),
        };
        let mut viewport = placed
            .scroll(ScrollSpec {
                stick_bottom: self.follow_end,
            })
            .children(self.children);
        if let Some(label) = self.label {
            viewport = viewport.label(label);
        }
        let style =
            ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover);
        viewport.scroll_bar_styled(style)
    }
}
