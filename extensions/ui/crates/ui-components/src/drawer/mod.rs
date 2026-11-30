//! An off-canvas drawer from the leading edge (the sidebar at Compact) or the
//! trailing edge (the inspector overlay). Its open fraction is one value in
//! the caller's [`DrawerState`]: the panel's edge and the scrim's opacity
//! follow it on the panel motion, retargeted rather than restarted, and a
//! drag moves it with the pointer. While open the panel is a modal: focus is
//! trapped in it and returns to the opener on close, and Escape or a tap on
//! the scrim closes it. Under reduced motion it opens and closes at once.

mod state;

pub use state::DrawerState;

use crate::layout::hairline;
use crate::motion;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{Anim, Drag, El, Phase, Transition, col, el};

// Why: the panel's width in body-text ems, about 320 points at the
// systemprompt brand's body size.
const MEASURE: f32 = 23.0;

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

/// A drawer's panel and scrim, mounted in the overlay layer.
pub struct Drawer<S> {
    key: String,
    label: String,
    side: DrawerSide,
    width: Option<f32>,
    reduced: bool,
    opener: Option<String>,
    access: Option<fn(&mut S) -> &mut DrawerState>,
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

    pub fn build(self, t: &Tokens, state: &DrawerState, layer: &mut Vec<El>) {
        let s = &t.layout.space;
        let k = &t.kit;
        let width = self.panel_width(t);
        let f = state.fraction();
        let access = self.access;
        // Why: a drag follows the pointer exactly; a toggle or a release
        // moves on the panel motion.
        let curve = if state.is_dragging() {
            Anim::INSTANT
        } else {
            motion::panel(t, self.reduced)
        };
        let scrim = el()
            .key(format!("{}-scrim", self.key))
            .absolute(s.none, s.none)
            .w_full()
            .h_full()
            .fill(k.c.scrim)
            .opacity(f)
            .opacity_motion(curve)
            .a11y_hidden();
        let scrim = motion::moving(scrim);
        let edge = match self.side {
            DrawerSide::Leading => [s.none, hairline(t), s.none, s.none],
            DrawerSide::Trailing => [s.none, s.none, s.none, hairline(t)],
        };
        let mut panel = col()
            .key(format!("{}-drawer", self.key))
            .w(width)
            .h_full()
            .fill(surface::fill(t, Elevation::Overlay))
            .border_sides(edge, k.c.border_base);
        panel = k.elevate(panel, &k.elevation.overlay);
        panel = match self.side {
            DrawerSide::Leading => panel.pin(Some(s.none), Some(s.none), None, Some(s.none)),
            DrawerSide::Trailing => panel.pin(None, Some(s.none), Some(s.none), Some(s.none)),
        };
        // Why: the panel's opacity follows the open fraction on the same
        // curve as its edge, so a closed panel never rests drawn out of view
        // and opening or closing never blinks it on or off in one frame.
        panel = motion::moving(panel)
            .offset((1.0 - f) * width * self.side.sign(), s.none)
            .offset_motion(curve)
            .opacity(f)
            .opacity_motion(curve);
        let side = self.side;
        if let Some(access) = access {
            panel = panel.on_drag(move |st: &mut S, d: &mut Drag, _| {
                let drawer = access(st);
                if d.phase == Phase::Down {
                    d.data = drawer.fraction();
                }
                drawer.drag_to(d.data - d.dx * side.sign() / width);
                if d.phase == Phase::Up {
                    drawer.release();
                }
            });
        }
        // Why: the panel stays mounted, parked past the edge, so its offset
        // is one curve a reversal retargets. Its content mounts while the
        // drawer is open or dragged and lands at once inside the moving
        // panel; on close it leaves on the panel's own curve and unmounts once
        // that exit ends, so it never vanishes while the panel still shows it
        // and nothing in a closed drawer takes focus.
        panel = panel.padding(s.md);
        if state.is_open() || state.is_dragging() {
            let content = col()
                .key("content")
                .w_full()
                .h_full()
                .gap(s.sm)
                .children(self.children)
                .instant_changes()
                .transition(Transition::opacity())
                .transition_motion(Anim::INSTANT, curve);
            panel = panel.child(content);
        }
        // Why: the content's exit keeps it in the tree while it leaves, so
        // its own removal cannot return focus; a zero-size marker beside it
        // that unmounts at once on close returns focus held in the panel.
        if let Some(opener) = self.opener
            && state.is_open()
        {
            panel = panel.child(motion::still(
                el().key("focus-return")
                    .absolute(s.none, s.none)
                    .focus_return(opener),
            ));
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
