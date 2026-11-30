//! The details panel in its three presentations: a third pane that slides
//! in and narrows the main column at Wide, a floating panel over the right
//! edge at Regular, and a page pushed from the right at Compact, which a
//! drag from the leading edge sends back.

use systemprompt_ui_components::drawer::{Drawer, DrawerSide, DrawerState};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, SwipeEdge, Transition, Tx, col};

use super::drawer::DrawerAccess;
use super::motion::over_travel;
use super::sidebar::open_width;
use super::{Dispatch, FrameIntent, strings};

// Why: the share of the page a back drag must cross before it commits, as
// the platform's own back gesture does.
const BACK_SHARE: f32 = 0.33;

pub(super) fn pane(t: &Tokens, content: Option<El>) -> El {
    let s = &t.layout.space;
    let w = open_width(t);
    let open = content.is_some();
    let slot = col()
        .key("inspector")
        .role("complementary")
        .label(strings::DETAILS)
        .expanded(open)
        .h_full()
        .w(if open { w } else { s.none })
        .motion(over_travel(t, t.motion.disclosure, w))
        .clip_soft(s.none);
    let Some(content) = content else {
        return slot.a11y_hidden();
    };
    let surface = Surface::new("inspector-surface")
        .elevation(Elevation::Raised)
        .notch(Notch::Small)
        .child(content)
        .build(t)
        .w(w - s.xs)
        .grow(1.0);
    slot.pr(s.xs).pb(s.xs).child(surface)
}

// Why: at Regular the panel is the kit's trailing drawer over the main
// column, bound to its own state in the host's.
pub(super) fn floating<S: 'static>(
    t: &Tokens,
    content: Option<El>,
    state: &DrawerState,
    access: DrawerAccess<S>,
    reduced: bool,
) -> Vec<El> {
    let mut layer = Vec::new();
    let mut drawer = Drawer::new("inspector", strings::DETAILS)
        .side(DrawerSide::Trailing)
        .bind(access)
        .opener("toggle-inspector")
        .width(open_width(t))
        .reduced_motion(reduced);
    if let Some(content) = content {
        drawer = drawer.child(content);
    }
    drawer.build(t, state, &mut layer);
    layer
}

pub(super) fn pushed<S: 'static>(t: &Tokens, content: El, width: f32, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
    let spring = over_travel(t, t.motion.disclosure, width);
    col()
        .key("inspector")
        .role("complementary")
        .label(strings::DETAILS)
        .pin(Some(s.none), Some(s.none), Some(s.none), Some(s.none))
        .fill(t.kit.c.surface_raised)
        .transition(Transition::offset(width, s.none))
        .transition_motion(spring, spring)
        .child(content)
        .on_edge_drag(
            SwipeEdge::Left,
            s.lg,
            move |state: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Up && !drag.cancelled() && drag.dx > width * BACK_SHARE {
                    tx.animated();
                    send(state, FrameIntent::ToggleInspector);
                }
            },
        )
}
