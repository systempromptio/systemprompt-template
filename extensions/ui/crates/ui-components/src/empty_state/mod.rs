//! What an empty list or view shows: one muted line where the content would
//! start. No icon, no heading, no centred block; an action that fills the
//! list belongs to the view's own toolbar.

use crate::theme::Tokens;
use crate::theme::rune::{El, Transition, text};

/// An empty list or view: one line, named by itself.
#[derive(Debug)]
pub struct EmptyState {
    key: String,
    line: String,
}

impl EmptyState {
    pub fn new(key: impl Into<String>, line: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            line: line.into(),
        }
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        text(self.line.clone())
            .key(self.key)
            .transition(Transition::none())
            .role("text")
            .label(self.line)
            .font(k.ty.ui)
            .color(k.c.text_muted)
            .wrap()
            .w_full()
            .px(s.md)
    }
}
