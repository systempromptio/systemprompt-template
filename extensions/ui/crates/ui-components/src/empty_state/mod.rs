//! What an empty list or view shows. Plain, it is one muted line where the
//! content would start, for a pane or a dense list. Headed, it is the block
//! of a list that is a whole page at Compact: a glyph, a title and one line,
//! centred. Neither carries an action; one that fills the list belongs to the
//! view's own toolbar.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Align, El, Icon, Transition, col, icon, text};
use crate::typography::{TextRole, role};

/// An empty list or view, named by its own words.
#[derive(Debug)]
pub struct EmptyState {
    key: String,
    line: String,
    head: Option<(&'static Icon, String)>,
}

impl EmptyState {
    pub fn new(key: impl Into<String>, line: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            line: line.into(),
            head: None,
        }
    }

    // Why: the headed block of a Compact page; the line under the title
    // may be empty, where the title says all there is.
    #[must_use]
    pub fn headed(mut self, glyph: &'static Icon, title: impl Into<String>) -> Self {
        self.head = Some((glyph, title.into()));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        match self.head {
            Some((glyph, title)) => block(t, self.key, glyph, title, self.line),
            None => plain(t, self.key, self.line),
        }
    }
}

fn plain(t: &Tokens, key: String, line: String) -> El {
    let k = &t.kit;
    text(line.clone())
        .key(key)
        .transition(Transition::none())
        .role("text")
        .label(line)
        .font(k.ty.ui)
        .color(k.c.text_muted)
        .wrap()
        .w_full()
        .px(t.layout.space.md)
}

fn block(t: &Tokens, key: String, glyph: &'static Icon, title: String, line: String) -> El {
    let s = &t.layout.space;
    let class = SizeClass::Compact;
    let said = if line.is_empty() {
        title.clone()
    } else {
        format!("{title} {line}")
    };
    let mut block = col()
        .key(key)
        .transition(Transition::none())
        .role("status")
        .label(said)
        .w_full()
        .items_center()
        .gap(s.xs)
        .px(s.lg)
        .py(s.xxl)
        .child(
            icon(glyph, t.icons.lg + t.icons.md)
                .key("glyph")
                .color(t.phone.text_tertiary)
                .a11y_hidden(),
        )
        .child(
            role(t, class, TextRole::BodyStrong, title)
                .key("title")
                .color(t.phone.text)
                .align(Align::Center)
                .wrap()
                .w_full()
                .pt(s.xs)
                .a11y_hidden(),
        );
    if !line.is_empty() {
        block = block.child(
            role(t, class, TextRole::Meta, line)
                .key("line")
                .color(t.phone.text_secondary)
                .align(Align::Center)
                .wrap()
                .w_full()
                .a11y_hidden(),
        );
    }
    block
}
