//! A comment mark in a page's right margin: the comment glyph and how many
//! threads sit on the block beside it, marked current while one of them is
//! selected, a press that opens them. Every block of a page that takes marks
//! has the margin column, so a flyout can open beside any block's margin.

use std::rc::Rc;

use crate::button::{ButtonKind, ButtonProps, ButtonSize};
use crate::glyphs;
use crate::theme::Tokens;
use crate::theme::rune::{El, Tx, col};

// Why: the margin's width in body-text ems, a mark with a two-digit count.
const MARGIN_EMS: f32 = 3.5;

type Press<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// The margin column beside block `n`, the part a flyout opens beside.
#[must_use]
pub fn margin_key(n: usize) -> String {
    format!("comment-margin-{n}")
}

/// The mark beside block `n`.
#[must_use]
pub fn mark_key(n: usize) -> String {
    format!("comment-mark-{n}")
}

/// One block's comment mark.
pub struct MarginMark<S> {
    key: String,
    label: String,
    count: usize,
    current: bool,
    press: Press<S>,
}

crate::opaque_debug!(MarginMark<S>; S);

impl<S: 'static> MarginMark<S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        count: usize,
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            count,
            current: false,
            press: Rc::new(press),
        }
    }

    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    #[must_use]
    pub const fn is_current(&self) -> bool {
        self.current
    }

    // Why: what the mark's drawing depends on, for a caller that keeps a
    // drawn block until it changes.
    #[must_use]
    pub fn version(&self) -> (&str, &str, usize, bool) {
        (&self.key, &self.label, self.count, self.current)
    }

    #[must_use]
    pub fn view(&self, t: &Tokens) -> El {
        let kind = if self.current {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        let press = Rc::clone(&self.press);
        ButtonProps::new(self.key.clone(), self.count.to_string())
            .glyph(&glyphs::COMMENT)
            .kind(kind)
            .size(ButtonSize::Small)
            .view_tx(t, move |state: &mut S, tx: &mut Tx| press(state, tx))
            .label(self.label.clone())
    }
}

/// The margin's width.
#[must_use]
pub fn margin_width(t: &Tokens) -> f32 {
    t.kit.ty.ui.size * MARGIN_EMS
}

/// The margin column beside block `n`, holding its mark when it has one.
#[must_use]
pub fn margin<S: 'static>(t: &Tokens, n: usize, mark: Option<&MarginMark<S>>) -> El {
    let column = col()
        .key(margin_key(n))
        .w(margin_width(t))
        .items_center();
    match mark {
        Some(mark) => column.child(mark.view(t)),
        None => column,
    }
}
