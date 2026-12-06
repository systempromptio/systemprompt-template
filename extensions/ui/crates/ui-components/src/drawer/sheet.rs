//! A bottom sheet: the narrow window's form of a drawer. It rises from the
//! bottom edge to a share of the window's height with the surface corner on
//! its top edge, over a scrim. While open it is a modal: focus is trapped in
//! it, Escape or a tap on the scrim closes it, and focus returns to the
//! control that opened it. Closed, nothing of it is mounted. Under reduced
//! motion it opens and closes at once.

use super::DrawerState;
use crate::motion;
use crate::size_class::SizeClass;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{Anim, El, Transition, col, el};

pub const SHEET: &str = "-sheet";

crate::opaque_debug!(Sheet<S>; S);

// Why: lint-ok: core-duplicate a slide-in drawer widget, not an ODF spreadsheet sheet
pub struct Sheet<S> {
    key: String,
    label: String,
    opener: Option<String>,
    access: Option<fn(&mut S) -> &mut DrawerState>,
    reduced: bool,
    children: Vec<El>,
}

impl<S: 'static> Sheet<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            opener: None,
            access: None,
            reduced: false,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub const fn bind(mut self, access: fn(&mut S) -> &mut DrawerState) -> Self {
        self.access = Some(access);
        self
    }

    #[must_use]
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }

    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: Vec<El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, t: &Tokens, state: &DrawerState, window_height: f32, layer: &mut Vec<El>) {
        if !state.is_open() {
            return;
        }
        let s = &t.layout.space;
        let k = &t.kit;
        let height = SizeClass::sheet_height(t, window_height);
        let curve = if self.reduced {
            Anim::INSTANT
        } else {
            motion::panel(t, false)
        };
        let scrim = el()
            .key(format!("{}{}", self.key, super::SCRIM))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .fill(k.c.scrim)
            .a11y_hidden();
        let content = col()
            .key("content")
            .w_full()
            .h_full()
            .gap(s.sm)
            .children(self.children);
        let mut panel = col()
            .key(format!("{}{SHEET}", self.key))
            .w_full()
            .h(height)
            .padding(s.md)
            .pin(Some(s.none), None, Some(s.none), Some(s.none))
            .corners(SizeClass::sheet_corners(t))
            .fill(surface::fill(t, Elevation::Overlay))
            .role("dialog")
            .label(self.label)
            .child(motion::still(content));
        panel = k.elevate(panel, &k.elevation.overlay);
        // Why: the sheet rises from past the bottom edge as it fades in, on
        // the panel motion the side drawers use, and leaves the same way.
        panel = motion::moving(panel)
            .transition(Transition::offset(s.none, height).combined(Transition::opacity()))
            .transition_motion(curve, curve);
        if let Some(opener) = self.opener {
            panel = panel.focus_return(opener);
        }
        panel = match self.access {
            Some(access) => panel.modal(true, move |st: &mut S| access(st).close()),
            None => panel.modal_trap(),
        };
        layer.push(if self.reduced {
            scrim
        } else {
            motion::overlay(t, scrim)
        });
        layer.push(panel);
    }
}
