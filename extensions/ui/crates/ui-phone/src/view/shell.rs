//! The shared frame.
//!
//! The header ([`super::chrome`]), the one connection strip, the page
//! ([`super::stack`]), and the navigation: an off-canvas drawer at Compact that
//! a drag from the leading edge opens, a fixed sidebar at Regular and Wide. The
//! drawer slides in over the page, which drifts toward the trailing side and
//! dims under the scrim with the falloff; a release opens or shuts it from
//! position and velocity, with the platform's snap when a drag changes it.
//! Sign-in has no frame. Nothing inside the frame moves unless a motion helper
//! names it (N1).

use systemprompt_ui_components::drawer::{Drawer, DrawerState};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::{
    Anim, Drag, El, Phase, SwipeEdge, Transition, Tx, col, row,
};

use super::chrome::{TOGGLE_KEY, header};
use super::connection_strip::{connection, strip};
use super::words::ShellWords as W;
use super::{Ctx, chat, nav, preferences, signin, stack};
use crate::platform::HapticKind;
use crate::route::Screen;
use crate::state::PhoneState;

pub const DRAWER_KEY: &str = "nav";
// Why: the drawer's share of the window at Compact (phone-experience.md
// section 2: about 85 percent), so the page it covers stays in view.
const DRAWER_SHARE: f32 = 0.85;
// Why: the sidebar's width at Regular in the theme's tall rows: room for a
// session title on one line.
const SIDEBAR_IN_ROWS: f32 = 7.0;

fn snap(state: &mut PhoneState, _open: bool) {
    state.platform().haptic(HapticKind::Snap);
}

fn open_drag(width: f32, lookahead: f32) -> impl Fn(&mut PhoneState, &mut Drag, &mut Tx) {
    move |state: &mut PhoneState, drag: &mut Drag, tx: &mut Tx| {
        if drag.phase == Phase::Up && drag.cancelled() {
            state.drawer.close();
            return;
        }
        state.drawer.drag_to_at(drag.dx / width, tx.clock());
        if drag.phase == Phase::Up && state.drawer.release_after(lookahead) {
            snap(state, state.drawer.is_open());
        }
    }
}

const fn drawer_of(s: &mut PhoneState) -> &mut DrawerState {
    &mut s.drawer
}

fn body(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let sp = &c.t.layout.space;
    let mut main = col()
        .key("main")
        .w_full()
        .h_full()
        .fill(c.t.phone.canvas)
        .child(header(c, s, screen));
    if let Some(strip) = strip(c, connection(s, screen)) {
        main = main.child(strip);
    }
    if let Some(words) = &s.notice {
        main = main.child(
            col().px(sp.md).child(
                InlineNotice::new("notice", words.clone())
                    .size_class(c.size)
                    .action(W::Dismiss.text(c.locale), |s: &mut PhoneState| {
                        s.notice = None;
                    })
                    .build(c.t),
            ),
        );
    }
    main.child(
        col()
            .key("page")
            .w_full()
            .grow(1.0)
            .min_h(sp.none)
            .child(stack::page(c, s, screen)),
    )
}

fn regular(c: &Ctx<'_>, s: &PhoneState, main: El) -> El {
    let sp = &c.t.layout.space;
    // Why: the navigation keeps the system's top and bottom insets clear
    // itself (`nav::nav`), the same at Compact and Regular.
    let width = c.t.layout.row_tall * SIDEBAR_IN_ROWS;
    let sidebar = col()
        .key("sidebar")
        .w(width)
        .h_full()
        .px(sp.xs)
        .fill(c.t.phone.canvas)
        .border_sides(
            [sp.none, hairline(c.t), sp.none, sp.none],
            c.t.phone.hairline,
        )
        .children(nav::nav(c, s));
    row()
        .key("frame")
        .w_full()
        .h_full()
        .child(sidebar)
        .child(main.grow(1.0).w_fit())
}

fn compact(c: &Ctx<'_>, s: &PhoneState, screen: &Screen, main: El) -> El {
    let sp = &c.t.layout.space;
    let lookahead = c.t.motion.release_lookahead;
    let width = (s.viewport.0 * DRAWER_SHARE).max(1.0);
    let settled = motion::drawer(c.t, c.reduced);
    let curve = if s.drawer.is_dragging() {
        Anim::INSTANT
    } else {
        settled
    };
    let shift = -motion::drift_offset(c.t, s.drawer.fraction(), width);
    let main = motion::moving(
        col()
            .key("main-shift")
            .w_full()
            .h_full()
            .offset(shift, sp.none)
            .offset_motion(curve)
            .transition(Transition::none()),
    )
    .child(motion::still(main));
    // Why: what the screens opened stands over the stack and under the
    // drawer, whose scrim and panel are pushed after it.
    let mut layer = c.overlay.drain(c, s);
    let mut drawer = Drawer::new(DRAWER_KEY, W::Navigation.text(c.locale))
        .bind(drawer_of)
        .opener(TOGGLE_KEY)
        .width(width)
        .surface(c.t.phone.canvas)
        .dim(c.t.phone.scrim)
        .curve(settled)
        .on_settle(snap)
        .reduced_motion(c.reduced);
    for child in nav::nav(c, s) {
        drawer = drawer.child(child);
    }
    drawer.build(c.t, &s.drawer, &mut layer);
    let frame = col()
        .key("frame")
        .w_full()
        .h_full()
        .child(main)
        .children(layer);
    if s.drawer.is_open() {
        frame
    } else if screen.is_pushed() {
        frame.on_edge_drag(
            SwipeEdge::Left,
            sp.lg,
            stack::back_drag(s.viewport.0, lookahead),
        )
    } else {
        frame.on_edge_drag(SwipeEdge::Left, sp.lg, open_drag(width, lookahead))
    }
}

// Why: a page with no drawer over it (sign-in, the sidebar's frame) under
// what its screens opened.
fn layered(c: &Ctx<'_>, s: &PhoneState, page: El) -> El {
    col()
        .key("layers")
        .w_full()
        .h_full()
        .child(page)
        .children(c.overlay.drain(c, s))
}

// Why: The frame around the screen on top of the stack.
pub(super) fn frame(c: &Ctx<'_>, s: &PhoneState) -> El {
    let screen = s.routes.top().clone();
    if screen == Screen::SignIn {
        return motion::still_root(layered(c, s, signin::sign_in(c, s)));
    }
    let main = body(c, s, &screen);
    preferences::open_settings_sheet(c, s);
    chat::sheets(c, s);
    let frame = if c.size.is_compact() {
        compact(c, s, &screen, main)
    } else {
        layered(c, s, regular(c, s, main))
    };
    motion::still_root(frame)
}
