//! The anchored popover drawn: a flyout set under a rectangle in the window
//! (a selection, a spot on a page), titled, holding a note field and its send
//! action, holding focus while it shows. A press outside asks the state, which
//! closes an empty popover and keeps a written one; Escape always closes it.
//! Where the person may only read, a note stands in the field's place.

use std::rc::Rc;

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};
use systemprompt_ui_theme::rune_kit::{Placement, popover};

use super::strings::PopoverWords;
use super::{Anchor, AnchoredState};
use crate::button::{ButtonKind, ButtonProps, ButtonSize};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::text_field::TextFieldProps;
use crate::typography::TextRole;

// Why: the flyout's widest measure in body-text ems, a short note's line.
const MEASURE: f32 = 24.0;

/// Where the caller keeps the popover's state and its note.
pub struct Access<S> {
    pub state: fn(&mut S) -> &mut AnchoredState,
    pub edit: fn(&mut S) -> &mut TextEdit,
}

impl<S> Clone for Access<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Access<S> {}

type Send<S> = Rc<dyn Fn(&mut S)>;

/// A popover anchored to a rectangle.
pub struct AnchoredPopover<S> {
    key: String,
    access: Access<S>,
    title: Option<String>,
    locale: Locale,
    class: SizeClass,
    editable: bool,
    busy: bool,
    error: Option<String>,
    send: Option<Send<S>>,
}

impl<S: 'static> AnchoredPopover<S> {
    pub fn new(key: impl Into<String>, access: Access<S>) -> Self {
        Self {
            key: key.into(),
            access,
            title: None,
            locale: Locale::En,
            class: SizeClass::Regular,
            editable: true,
            busy: false,
            error: None,
            send: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    #[must_use]
    pub fn on_send(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.send = Some(Rc::new(f));
        self
    }

    pub fn build(self, t: &Tokens, state: &AnchoredState, edit: &TextEdit, layer: &mut Vec<El>) {
        let access = self.access;
        let Some(spot) = state.spot() else {
            return;
        };
        let s = &t.layout.space;
        let anchor = format!("{}-anchor", self.key);
        layer.push(place(&anchor, spot));
        let title = self
            .title
            .clone()
            .unwrap_or_else(|| PopoverWords::NewComment.text(self.locale).to_owned());
        let body = if self.editable {
            self.field(t, state, edit)
        } else {
            text(PopoverWords::ReadOnly.text(self.locale))
                .key(format!("{}-note", self.key))
                .font(TextRole::Body.style(t, self.class))
                .color(t.kit.c.text_muted)
                .wrap()
                .w_full()
        };
        let surface = col()
            .key(format!("{}-content", self.key))
            .role("dialog")
            .label(title.clone())
            .w_full()
            .max_w(t.kit.ty.ui.size * MEASURE)
            .padding(s.md)
            .gap(s.sm)
            .child(
                text(title)
                    .key("title")
                    .font(TextRole::ItemTitle.style(t, self.class))
                    .color(t.kit.c.text_base)
                    .a11y_hidden(),
            )
            .child(body)
            .on_key(move |st: &mut S, ev: &KeyEvent, _: &mut Tx| escape(st, ev, access))
            .modal(true, move |st: &mut S| {
                (access.state)(st).outside();
                settle(st, access);
            });
        let surface = crate::surface::material(t, surface, crate::surface::Material::Flyout);
        let placed = popover::anchored(
            &t.kit,
            crate::motion::still(surface),
            &anchor,
            Placement::BottomStart,
            s.xs,
        );
        layer.push(crate::motion::flyout(t, placed));
    }

    fn field(&self, t: &Tokens, state: &AnchoredState, edit: &TextEdit) -> El {
        let access = self.access;
        let s = &t.layout.space;
        let label = self
            .title
            .clone()
            .unwrap_or_else(|| PopoverWords::NewComment.text(self.locale).to_owned());
        let input = TextFieldProps::new(format!("{}-field", self.key), label)
            .labelless()
            .autofocus()
            .error(self.error.clone())
            .disabled(self.busy)
            .view_with(t, edit, access.edit, move |input| {
                input
                    .on_change(move |st: &mut S, _| {
                        let draft = (access.edit)(st).text.clone();
                        (access.state)(st).set_draft(draft);
                    })
                    .on_key(move |st: &mut S, ev: &KeyEvent, _: &mut Tx| escape(st, ev, access))
            });
        let size = if self.class.is_compact() {
            ButtonSize::Large
        } else {
            ButtonSize::Small
        };
        let empty = state.draft().trim().is_empty();
        let button = ButtonProps::new(
            format!("{}-send", self.key),
            PopoverWords::Send.text(self.locale),
        )
        .kind(ButtonKind::Primary)
        .size(size)
        .disabled(empty)
        .busy(self.busy);
        let button = match self.send.clone() {
            Some(f) => button.view(t, move |st: &mut S| f(st)),
            None => button.disabled(true).view(t, |_: &mut S| {}),
        };
        col()
            .w_full()
            .gap(s.xs)
            .child(input)
            .child(row().w_full().justify_end().child(button))
    }
}

fn place(key: &str, at: Anchor) -> El {
    el().key(key.to_owned())
        .role("none")
        .absolute(at.x, at.y)
        .w(at.w)
        .h(at.h)
        .a11y_hidden()
}

fn escape<S>(st: &mut S, ev: &KeyEvent, access: Access<S>) -> bool {
    if !matches!(ev.key, Key::Escape) {
        return false;
    }
    (access.state)(st).escape();
    settle(st, access);
    true
}

// Why: a closed popover drops its note, so the next one opens empty.
fn settle<S>(st: &mut S, access: Access<S>) {
    if (access.state)(st).spot().is_none() {
        (access.edit)(st).clear();
    }
}

impl<S> std::fmt::Debug for Access<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Access").finish_non_exhaustive()
    }
}

impl<S> std::fmt::Debug for AnchoredPopover<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnchoredPopover")
            .field("key", &self.key)
            .field("title", &self.title)
            .field("locale", &self.locale)
            .field("editable", &self.editable)
            .field("busy", &self.busy)
            .finish_non_exhaustive()
    }
}
