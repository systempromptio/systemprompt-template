//! The compact frame's drawer, on the kit's [`Drawer`]: the sidebar about
//! 85 percent of the window wide from the leading edge. The kit moves the
//! panel and the scrim on one retargeted spring, traps focus and returns it
//! to the toggle, and closes on Escape or a scrim tap. The frame adds what
//! the kit leaves to its caller: a drag in from the window's leading edge
//! that the drawer follows and releases with the finger's speed, and the
//! page under it shifting a step with the drawer's fraction.

use systemprompt_ui_components::drawer::{Drawer, DrawerState};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, SwipeEdge, Tx, col};

use super::strings;

// Why: the drawer's share of the window: wide enough for the list, narrow
// enough that the page it covers stays in view as the way back.
const DRAWER_SHARE: f32 = 0.85;

// Why: how far the page under an open drawer shrinks, as a share of its
// size: enough to read as set back, too little to change its layout.
const RECEDE: f32 = 0.04;

/// How the frame reaches a drawer's state in the host's.
pub type DrawerAccess<S> = fn(&mut S) -> &mut DrawerState;

pub(super) struct Compact<S> {
    pub state: DrawerState,
    pub access: DrawerAccess<S>,
    pub window: f32,
    pub edge: bool,
    pub reduced: bool,
}

pub(super) fn compact<S: 'static>(t: &Tokens, d: &Compact<S>, page: El, sidebar: El) -> El {
    let s = &t.layout.space;
    let w = (d.window * DRAWER_SHARE).max(1.0);
    let f = d.state.fraction();
    let spring = if d.state.is_dragging() {
        t.motion.press
    } else {
        t.motion.disclosure
    };
    // Why: the page under the drawer recedes a step in place rather than
    // sliding, so it never runs past the window's edge.
    let page = page.scale(1.0 - f * RECEDE).scale_motion(spring);
    let mut layer = Vec::new();
    Drawer::new("nav", strings::SIDEBAR)
        .bind(d.access)
        .opener("toggle-sidebar")
        .width(w)
        .reduced_motion(d.reduced)
        .child(sidebar)
        .build(t, &d.state, &mut layer);
    let root = col()
        .key("drawer-stack")
        .w_full()
        .h_full()
        .child(page)
        .children(layer);
    if d.state.is_open() || !d.edge {
        return root;
    }
    let access = d.access;
    root.on_edge_drag(
        SwipeEdge::Left,
        s.lg,
        move |state: &mut S, drag: &mut Drag, _: &mut Tx| {
            let drawer = access(state);
            drawer.drag_to(drag.dx / w);
            if drag.phase == Phase::Up {
                drawer.release();
            }
        },
    )
}
