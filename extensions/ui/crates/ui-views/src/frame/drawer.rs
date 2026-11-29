//! The compact frame's drawer: the sidebar as an off-canvas panel about 85
//! percent of the width over the page. The toggle or a finger dragged in
//! from the leading edge opens it: while the finger moves the drawer follows
//! it, and on release it springs open or shut from where it is drawn. A
//! scrim fades in with its progress and the page under it shifts a step; a
//! tap on the scrim, Escape or the system Back closes it. Focus is held in
//! the open drawer and goes back to the toggle when it closes.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, SwipeEdge, Tx, col};

use super::motion::over_travel;
use super::{Dispatch, FrameIntent, strings};

// Why: the drawer's share of the window: wide enough for the list, narrow
// enough that the page it covers stays in view as the way back.
const DRAWER_SHARE: f32 = 0.85;

/// The edge drag in flight, held in the host's state so the drawer follows
/// the finger: `dx` is the finger's travel in points since it left the edge.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DrawerDrag {
    pub dx: f32,
}

/// How the frame reaches the drag in the host's state.
pub type DrawerAccess<S> = fn(&mut S) -> &mut DrawerDrag;

pub(super) struct Drawer<S> {
    pub open: bool,
    pub drag: DrawerDrag,
    pub width: f32,
    pub edge: bool,
    pub send: Dispatch<S>,
    pub access: DrawerAccess<S>,
}

pub(super) fn width(window: f32) -> f32 {
    window * DRAWER_SHARE
}

pub(super) fn compact<S: 'static>(t: &Tokens, d: &Drawer<S>, page: El, sidebar: El) -> El {
    let s = &t.layout.space;
    let k = &t.kit;
    let w = width(d.width).max(1.0);
    let progress = if d.open {
        1.0
    } else {
        (d.drag.dx / w).clamp(0.0, 1.0)
    };
    let spring = over_travel(t, t.motion.disclosure, w);
    let send = d.send;
    let page = page.offset(progress * s.lg, s.none).offset_motion(spring);
    let mut scrim = col()
        .key("scrim")
        .pin(Some(s.none), Some(s.none), Some(s.none), Some(s.none))
        .fill(k.c.scrim)
        .opacity(progress)
        .opacity_motion(spring)
        .a11y_hidden();
    if d.open {
        scrim = scrim.on_press(move |state: &mut S| send(state, FrameIntent::ToggleSidebar));
    }
    let mut drawer = col()
        .key("drawer")
        .role("dialog")
        .label(strings::SIDEBAR)
        .w(w)
        .pin(Some(s.none), Some(s.none), None, Some(s.none))
        .fill(k.c.layer_01)
        .offset((progress - 1.0) * w, s.none)
        .offset_motion(spring)
        .child(sidebar);
    drawer = if d.open {
        drawer.modal(true, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        })
    } else {
        drawer.inert().a11y_hidden()
    };
    let root = col()
        .key("drawer-stack")
        .w_full()
        .h_full()
        .child(page)
        .child(scrim)
        .child(drawer);
    if d.open || !d.edge {
        return root;
    }
    let access = d.access;
    root.on_edge_drag(
        SwipeEdge::Left,
        s.lg,
        move |state: &mut S, drag: &mut Drag, tx: &mut Tx| {
            if drag.phase == Phase::Up {
                let opens = !drag.cancelled() && drag.dx > w / 2.0;
                access(state).dx = 0.0;
                tx.animated();
                if opens {
                    send(state, FrameIntent::ToggleSidebar);
                }
            } else {
                access(state).dx = drag.dx.clamp(0.0, w);
            }
        },
    )
}
