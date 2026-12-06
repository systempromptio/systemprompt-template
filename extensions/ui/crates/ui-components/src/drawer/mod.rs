//! An off-canvas drawer from the leading edge (the sidebar at Compact) or the
//! trailing edge (the inspector overlay).
//!
//! Its open fraction is one value in the caller's [`DrawerState`]: the panel's
//! edge and the scrim's opacity follow it on the panel motion, retargeted
//! rather than restarted, and a drag moves it with the pointer. Closed and at
//! rest nothing of it is mounted. While open the panel is a modal: focus is
//! trapped in it and returns to the opener on close, and Escape or a tap on the
//! scrim closes it. Under reduced motion it opens and closes at once, and the
//! panel is opaque while it is mounted.
//!
//! The phone gives it its own surface ([`Drawer::surface`]), a scrim with
//! the falloff ([`Drawer::dim`]), the `drawer` spring ([`Drawer::curve`]),
//! and hears when a drag settles it ([`Drawer::on_settle`]); a release reads
//! the finger's velocity from the clocked drag ([`DrawerState::drag_to_at`]).

mod layer;
mod sheet;
mod shell;
mod state;
mod words;

pub use sheet::{SHEET, Sheet};
pub use shell::{DETAILS, DETAILS_BUTTON, NAV, ShellDetails, ShellNav, TITLE, ViewShell};
pub use state::DrawerState;
pub use words::ShellWords;

use crate::layout::hairline;
use crate::motion;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{Anim, Color, Drag, El, Phase, Transition, col, el};

// Why: the panel's width in body-text ems, about 320 points at the
// systemprompt brand's body size.
const MEASURE: f32 = 23.0;

pub const PANEL: &str = "-drawer";

pub const SCRIM: &str = "-scrim";

/// Which window edge the drawer comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum DrawerSide {
    #[default]
    Leading,
    Trailing,
}

impl DrawerSide {
    const fn sign(self) -> f32 {
        match self {
            Self::Leading => -1.0,
            Self::Trailing => 1.0,
        }
    }
}

crate::opaque_debug!(Drawer<S>; S);

/// A drawer's panel and scrim, mounted in the overlay layer.
pub struct Drawer<S> {
    key: String,
    label: String,
    side: DrawerSide,
    width: Option<f32>,
    reduced: bool,
    opener: Option<String>,
    access: Option<fn(&mut S) -> &mut DrawerState>,
    settle: Option<fn(&mut S, bool)>,
    surface: Option<Color>,
    dim: Option<Color>,
    curve: Option<Anim>,
    children: Vec<El>,
}

impl<S: 'static> Drawer<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            side: DrawerSide::Leading,
            width: None,
            reduced: false,
            opener: None,
            access: None,
            settle: None,
            surface: None,
            dim: None,
            curve: None,
            children: Vec::new(),
        }
    }

    // Why: where the drawer's state lives in the caller's, so a drag, Escape
    // and a scrim tap can move it. Without it the drawer only shows the state
    // it is given (a gallery picture) and traps focus without closing.
    #[must_use]
    pub const fn bind(mut self, access: fn(&mut S) -> &mut DrawerState) -> Self {
        self.access = Some(access);
        self
    }

    // Why: the key of the control that opened the drawer; focus returns to
    // it when the drawer closes.
    #[must_use]
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }

    #[must_use]
    pub const fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    // Why: pass `Cx::is_reduced_motion`: the drawer then opens and closes
    // at once.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    // Why: called with the new open state when a drag on the panel lets go
    // and changes it, so the caller can play the platform's snap.
    #[must_use]
    pub const fn on_settle(mut self, settle: fn(&mut S, bool)) -> Self {
        self.settle = Some(settle);
        self
    }

    // Why: a flat panel in this colour, outlined by the hairline only, in
    // place of the overlay surface and its shadow.
    #[must_use]
    pub const fn surface(mut self, fill: Color) -> Self {
        self.surface = Some(fill);
        self
    }

    // Why: the scrim at full strength; its opacity follows the open fraction
    // with the falloff (`motion::dim_level`) instead of linearly.
    #[must_use]
    pub const fn dim(mut self, scrim: Color) -> Self {
        self.dim = Some(scrim);
        self
    }

    // Why: the curve a toggle or a release settles on, in place of the panel
    // motion; a drag still follows the pointer exactly.
    #[must_use]
    pub const fn curve(mut self, curve: Anim) -> Self {
        self.curve = Some(curve);
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    // Why: The panel's width, for a caller that maps an edge drag's travel
    // to a fraction.
    #[must_use]
    pub fn panel_width(&self, t: &Tokens) -> f32 {
        self.width.unwrap_or(t.kit.ty.ui.size * MEASURE)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one element tree or match, read top to bottom"
    )]
    pub fn build(self, t: &Tokens, state: &DrawerState, layer: &mut Vec<El>) {
        let s = &t.layout.space;
        let k = &t.kit;
        let width = self.panel_width(t);
        let f = state.fraction();
        let access = self.access;
        let settle = self.settle;
        let lookahead = t.motion.release_lookahead;
        let exit = if self.reduced {
            Anim::INSTANT
        } else {
            self.curve.unwrap_or_else(|| motion::panel(t, false))
        };
        // Why: a drag follows the pointer exactly; a toggle or a release
        // moves on the panel motion.
        let curve = if state.is_dragging() {
            Anim::INSTANT
        } else {
            exit
        };
        // Why: the scrim and the panel mount while the drawer is open or
        // dragged and enter and leave as one, on the same curve: the panel
        // slides from past its edge as both fade. Closed and at rest nothing
        // of the drawer is laid out, so nothing sits past the window's edge
        // and nothing waits there at opacity 0 to enter later.
        if !(state.is_open() || state.is_dragging()) {
            return;
        }
        let (scrim_fill, scrim_level) = self
            .dim
            .map_or((k.c.scrim, f), |scrim| (scrim, motion::dim_level(t, f)));
        let scrim = el()
            .key(format!("{}{SCRIM}", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .fill(scrim_fill)
            .opacity(scrim_level)
            .opacity_motion(curve)
            .a11y_hidden();
        // Why: a toggled scrim fades as the kit's overlay does, in on `normal`
        // and out on `fast` (N1: a timed fade is on a motion token); while a
        // drag holds it, its level follows the finger.
        let scrim = if self.reduced || state.is_dragging() {
            motion::moving(scrim)
                .transition(Transition::opacity())
                .transition_motion(curve, exit)
        } else {
            motion::overlay(t, scrim)
        };
        let edge = match self.side {
            DrawerSide::Leading => [s.none, hairline(t), s.none, s.none],
            DrawerSide::Trailing => [s.none, s.none, s.none, hairline(t)],
        };
        let mut panel = col()
            .key(format!("{}{PANEL}", self.key))
            .w(width)
            .h_full()
            .padding(s.md)
            .fill(
                self.surface
                    .unwrap_or_else(|| surface::fill(t, Elevation::Overlay)),
            )
            .border_sides(edge, k.c.border_base);
        if self.surface.is_none() {
            panel = k.elevate(panel, &k.elevation.overlay);
        }
        panel = match self.side {
            DrawerSide::Leading => panel.pin(Some(s.none), Some(s.none), None, Some(s.none)),
            DrawerSide::Trailing => panel.pin(None, Some(s.none), Some(s.none), Some(s.none)),
        };
        // Why: while mounted the panel's edge and opacity follow the open
        // fraction (a drag holds it part way) on the drawer's own spring, not
        // a timed fade (N1); its entrance and exit carry it the rest of the
        // way to and from past its edge. An opaque slide alone reads to the
        // motion gate as a pop-in at the edge, so the panel arrives with its
        // opacity on the same spring as its edge. Under reduced motion it is
        // opaque while mounted: a drag still moves its edge with the finger,
        // and nothing fades.
        let shown = if self.reduced { 1.0 } else { f };
        panel = motion::moving(panel)
            .offset((1.0 - f) * width * self.side.sign(), s.none)
            .offset_motion(curve)
            .opacity(shown)
            .opacity_motion(curve)
            .transition(
                Transition::offset(width * self.side.sign(), s.none)
                    .combined(Transition::opacity()),
            )
            .transition_motion(curve, exit);
        let side = self.side;
        if let Some(access) = access {
            panel = panel.on_drag(move |st: &mut S, d: &mut Drag, tx| {
                let drawer = access(st);
                if d.phase == Phase::Down {
                    d.data = drawer.fraction();
                }
                drawer.drag_to_at(d.data - d.dx * side.sign() / width, tx.clock());
                if d.phase == Phase::Up && drawer.release_after(lookahead) {
                    let open = drawer.is_open();
                    if let Some(settle) = settle {
                        settle(st, open);
                    }
                }
            });
        }
        // Why: the content lands at once inside the moving panel and leaves
        // with it; the panel's removal returns focus to the opener.
        let content = col()
            .key("content")
            .w_full()
            .h_full()
            .gap(s.sm)
            .children(self.children);
        panel = panel.child(motion::still(content));
        if let Some(opener) = self.opener {
            panel = panel.focus_return(opener);
        }
        panel = if state.is_open() {
            let panel = panel.role("dialog").label(self.label);
            match access {
                Some(access) => panel.modal(true, move |st: &mut S| access(st).close()),
                None => panel.modal_trap(),
            }
        } else {
            panel.a11y_hidden()
        };
        layer.push(scrim);
        layer.push(panel);
    }
}
