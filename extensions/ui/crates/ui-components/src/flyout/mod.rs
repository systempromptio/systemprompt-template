//! A flyout set beside a part already drawn, found by its key.
//!
//! The part is a mark in a page's margin or a toggle in a bar. The flyout is
//! titled, holds what the caller gives it and closes on Escape or a press
//! outside. Rune-kit flips and clamps it to stay inside the window.

use std::rc::Rc;

use crate::popover::fade_from;
use crate::size_class::SizeClass;
use crate::surface::{Material, material};
use crate::theme::Tokens;
use crate::theme::rune::{El, Key, KeyEvent, Tx, col, text};
use crate::theme::rune_kit::popover;
use crate::typography::TextRole;

pub use crate::theme::rune_kit::Placement;

// Why: the flyout's widest measure in body-text ems, a short thread's line.
const MEASURE: f32 = 24.0;

type Close<S> = Rc<dyn Fn(&mut S)>;

/// A flyout beside the part keyed `anchor`.
pub struct Flyout<S> {
    key: String,
    anchor: String,
    label: String,
    title: Option<String>,
    body: Vec<El>,
    placement: Placement,
    class: SizeClass,
    close: Option<Close<S>>,
}

crate::opaque_debug!(Flyout<S>; S);

impl<S: 'static> Flyout<S> {
    pub fn new(
        key: impl Into<String>,
        anchor: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            anchor: anchor.into(),
            label: label.into(),
            title: None,
            body: Vec::new(),
            placement: Placement::RightStart,
            class: SizeClass::Regular,
            close: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub const fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn on_close(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(Rc::new(f));
        self
    }

    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) {
        let s = &t.layout.space;
        let mut surface = col()
            .key(self.key.clone())
            .role("dialog")
            .label(self.label)
            .w_full()
            .max_w(t.kit.ty.ui.size * MEASURE)
            .padding(s.md)
            .gap(s.sm);
        if let Some(title) = self.title {
            surface = surface.child(
                text(title)
                    .key(format!("{}-title", self.key))
                    .font(TextRole::ItemTitle.style(t, self.class))
                    .color(t.kit.c.text_base)
                    .a11y_hidden(),
            );
        }
        surface = surface.children(self.body);
        if let Some(close) = self.close {
            let escape = Rc::clone(&close);
            surface = surface
                .on_key(move |st: &mut S, ev: &KeyEvent, _: &mut Tx| {
                    if ev.key != Key::Escape {
                        return false;
                    }
                    escape(st);
                    true
                })
                .modal(true, move |st: &mut S| close(st));
        }
        let surface = material(t, surface, Material::Flyout);
        let from = layer.len();
        layer.push(popover::anchored(
            &t.kit,
            crate::motion::still(surface),
            &self.anchor,
            self.placement,
            s.xs,
        ));
        fade_from(t, layer, from);
    }
}
