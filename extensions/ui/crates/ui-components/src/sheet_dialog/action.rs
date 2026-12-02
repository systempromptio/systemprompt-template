//! A sheet dialog's foot: its buttons, a row at Regular and Wide and a
//! column of full-width buttons at Compact, and the dirty guard's question
//! with its two answers.

use std::rc::Rc;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, col, row, text};

use super::strings::SheetWords;
use crate::button::{self, ButtonKind, ButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::typography::TextRole;

pub(super) type Handler<S> = Rc<dyn Fn(&mut S)>;

/// A foot button of a sheet dialog.
pub struct SheetAction<S> {
    key: String,
    label: String,
    kind: ButtonKind,
    disabled: bool,
    busy: bool,
    press: Handler<S>,
}

impl<S: 'static> SheetAction<S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: ButtonKind::Secondary,
            disabled: false,
            busy: false,
            press: Rc::new(press),
        }
    }

    #[must_use]
    pub const fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub(super) fn build(self, t: &Tokens, class: SizeClass) -> El {
        let press = self.press;
        let el = ButtonProps::new(self.key, self.label)
            .kind(self.kind)
            .disabled(self.disabled)
            .busy(self.busy)
            .view(t, move |s: &mut S| press(s));
        button::fit(class, el)
    }
}

pub(super) fn line(t: &Tokens, class: SizeClass, children: Vec<El>) -> El {
    let s = &t.layout.space;
    if class.is_compact() {
        col().key("actions").w_full().gap(s.xs).children(children)
    } else {
        row()
            .key("actions")
            .w_full()
            .gap(s.xs)
            .justify_end()
            .children(children)
    }
}

pub(super) fn question<S: 'static>(
    t: &Tokens,
    (class, locale): (SizeClass, Locale),
    keep: Handler<S>,
    discard: Handler<S>,
) -> El {
    let s = &t.layout.space;
    let k = &t.kit;
    let keep = ButtonProps::new("keep", SheetWords::Keep.text(locale))
        .view(t, move |st: &mut S| keep(st))
        .autofocus();
    let discard = ButtonProps::new("discard", SheetWords::Discard.text(locale))
        .kind(ButtonKind::Danger)
        .view(t, move |st: &mut S| discard(st));
    col()
        .key("ask")
        .role("alertdialog")
        .label(SheetWords::DiscardTitle.text(locale))
        .description(SheetWords::DiscardText.text(locale))
        .w_full()
        .gap(s.xs)
        .child(
            text(SheetWords::DiscardTitle.text(locale))
                .font(TextRole::BodyStrong.style(t, class))
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .child(
            text(SheetWords::DiscardText.text(locale))
                .font(TextRole::Body.style(t, class))
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .a11y_hidden(),
        )
        .child(line(
            t,
            class,
            vec![button::fit(class, keep), button::fit(class, discard)],
        ))
}

impl<S> std::fmt::Debug for SheetAction<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SheetAction")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .field("busy", &self.busy)
            .finish_non_exhaustive()
    }
}
