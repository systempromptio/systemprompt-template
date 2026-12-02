//! A read-only list of titled items at the compact row height:
//!
//! a title, an optional detail under it, and, when any item carries one, a done
//! mark before each (a check for done, an empty slot of the same size for not
//! yet), so the titles line up.
//!
//! Not a picker: nothing is pressable, and an empty list says so in one line.

use crate::empty_state::EmptyState;
use crate::feedback::Tone;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, el, icon, row, text};
use crate::theme::rune_kit::glyphs;
use crate::typography::TextRole;

/// One item: a title, an optional detail, and whether it is done when the
/// list tracks that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataItem {
    pub title: String,
    pub detail: Option<String>,
    pub done: Option<bool>,
}

/// A read-only list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataList {
    key: String,
    label: String,
    items: Vec<DataItem>,
    empty: String,
    marks: Option<(String, String)>,
}

impl DataList {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: Vec::new(),
            empty: String::new(),
            marks: None,
        }
    }

    #[must_use]
    pub fn items(mut self, items: Vec<DataItem>) -> Self {
        self.items = items;
        self
    }

    #[must_use]
    pub fn empty(mut self, line: impl Into<String>) -> Self {
        self.empty = line.into();
        self
    }

    // Why: the words a reader hears after a tracked item's title, done and
    // not yet, since the mark itself is hidden as decoration.
    #[must_use]
    pub fn marks(mut self, done: impl Into<String>, open: impl Into<String>) -> Self {
        self.marks = Some((done.into(), open.into()));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let root = col()
            .key(self.key.clone())
            .role("list")
            .label(self.label)
            .w_full();
        if self.items.is_empty() {
            return root.child(EmptyState::new(format!("{}-empty", self.key), self.empty).build(t));
        }
        let tracked = self.items.iter().any(|i| i.done.is_some());
        let rows = self.items.into_iter().enumerate().map(|(i, item)| {
            let mut spoken = item.title.clone();
            if let (Some(done), Some((yes, no))) = (item.done, &self.marks) {
                spoken = format!("{spoken}, {}", if done { yes } else { no });
            }
            if let Some(detail) = &item.detail {
                spoken = format!("{spoken}. {detail}");
            }
            let mut line = row()
                .key(format!("{}-item-{i}", self.key))
                .role("listitem")
                .label(spoken)
                .w_full()
                .min_h(t.density.compact.row)
                .px(s.sm)
                .py(s.xxs)
                .gap(s.sm);
            if tracked {
                line = line.child(mark(t, &self.key, i, item.done == Some(true)));
            }
            line.child(copy(t, item))
        });
        root.children(rows)
    }
}

fn mark(t: &Tokens, key: &str, i: usize, done: bool) -> El {
    let side = t.icons.sm;
    if done {
        return icon(&glyphs::CHECK, side)
            .key(format!("{key}-done-{i}"))
            .color(Tone::Success.colors(t).fg)
            .a11y_hidden();
    }
    el().key(format!("{key}-open-{i}"))
        .size(side, side)
        .a11y_hidden()
}

fn copy(t: &Tokens, item: DataItem) -> El {
    let mut copy = col()
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .a11y_hidden()
        .child(
            text(item.title)
                .font(TextRole::Body.style(t, SizeClass::Regular))
                .color(TextRole::Body.ink(t))
                .wrap(),
        );
    if let Some(detail) = item.detail {
        copy = copy.child(
            text(detail)
                .font(TextRole::Meta.style(t, SizeClass::Regular))
                .color(TextRole::Meta.ink(t))
                .wrap(),
        );
    }
    copy
}
