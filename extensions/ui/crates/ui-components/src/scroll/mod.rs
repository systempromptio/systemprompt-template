//! A vertical scroll area with the kit's scroll bar, drawn in the theme's
//! scrollbar colours.

use crate::theme::Tokens;
use crate::theme::rune::{El, ScrollSpec, col};
use crate::theme::rune_kit::{ScrollBar, ScrollBarStyle};

/// A scroll viewport that fills the space its parent gives it.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct ScrollArea {
    key: String,
    label: Option<String>,
    follow_end: bool,
    children: Vec<El>,
}

impl ScrollArea {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: None,
            follow_end: false,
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
        let mut viewport = col()
            .key(self.key)
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(t.layout.space.none)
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
