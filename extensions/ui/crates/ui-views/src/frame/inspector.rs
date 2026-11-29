//! The details panel in its three presentations: a third pane that slides
//! in and narrows the main column at Wide, a floating panel over the right
//! edge at Regular, and a page pushed from the right at Compact, which a
//! drag from the leading edge sends back.

use systemprompt_ui_components::motion::overlay;
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Phase, SwipeEdge, Transition, Tx, Vec2, col,
};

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

pub(super) fn floating(t: &Tokens, content: El) -> El {
    let s = &t.layout.space;
    let panel = Surface::new("inspector")
        .elevation(Elevation::Floating)
        .notch(Notch::Small)
        .label(strings::DETAILS)
        .child(content)
        .build(t)
        .role("complementary")
        .w(open_width(t))
        .pin(None, Some(t.layout.row_tall), Some(s.xs), Some(s.xs));
    overlay(t, panel, Vec2::new(1.0, 0.5))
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
