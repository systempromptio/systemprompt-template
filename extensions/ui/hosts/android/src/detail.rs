//! The second spike view: a list row that opens a detail page through Rune's
//! matched transition, and a left-edge drag that takes the detail back.
//!
//! Rune cannot drive a matched flight's progress from a gesture at the pin
//! (the flight is a spring the commit starts, with no progress input), so this
//! is the fallback: the edge drag moves the detail page under the finger, and
//! a release past the threshold or a fling closes it, so the matched card
//! flies home from where it was drawn on a spring shortened by the release
//! speed. A short release springs the page back.

use std::time::Instant;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Anim, Drag, El, Haptic, ImpactStrength, Phase, Spring, SwipeEdge, Tx, col, text,
};

pub const ROW_KEY: &str = "inbox-row";
pub const ROW_TITLE: &str = "Quarterly review";
pub const PAGE_KEY: &str = "detail";
pub const CARD_KEY: &str = "detail-card";
pub const BACK_KEY: &str = "detail-back";
pub const BACK_LABEL: &str = "Back";
pub const CARD_ID: &str = "inbox-card";
pub const EDGE_WIDTH: f32 = 24.0;
pub const CLOSE_FRACTION: f32 = 0.33;
pub const FLING_SPEED: f32 = 800.0;
const CARD_RADIUS: f32 = 12.0;

/// What a release did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Release {
    Close { velocity: f32 },
    Stay,
}

/// The detail page's state: open or not, and the drag in progress.
#[derive(Debug, Default)]
pub struct Detail {
    pub open: bool,
    pub drag: f32,
    pub velocity: f32,
    pub closes: u32,
    sample: Option<(Instant, f32)>,
}

impl Detail {
    pub const fn dragging(&self) -> bool {
        self.sample.is_some()
    }

    pub fn track(&mut self, dx: f32, now: Instant) {
        let dx = dx.max(0.0);
        if let Some((then, last)) = self.sample {
            let dt = now.saturating_duration_since(then).as_secs_f32();
            if dt > 0.0 {
                self.velocity = (dx - last) / dt;
            }
        }
        self.sample = Some((now, dx));
        self.drag = dx;
    }

    pub fn release(&mut self, width: f32, cancelled: bool) -> Release {
        let velocity = self.velocity;
        let close = !cancelled && (self.drag > width * CLOSE_FRACTION || velocity > FLING_SPEED);
        self.sample = None;
        self.drag = 0.0;
        self.velocity = 0.0;
        if close {
            self.open = false;
            self.closes += 1;
            Release::Close { velocity }
        } else {
            Release::Stay
        }
    }
}

/// How fast the card flies home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Return {
    Settle,
    Fling,
}

pub const fn return_for(velocity: f32) -> Return {
    if velocity > FLING_SPEED {
        Return::Fling
    } else {
        Return::Settle
    }
}

// Why: Rune takes no initial velocity for a matched flight, so a fling flies
// home on the theme's quicker control spring instead of its reflow spring.
pub const fn return_spring(t: &Tokens, kind: Return) -> Spring {
    match kind {
        Return::Settle => t.motion.reflow,
        Return::Fling => t.motion.control,
    }
}

pub fn row<S: 'static>(t: &Tokens, lens: fn(&mut S) -> &mut Detail) -> El {
    ListRow::new(ROW_KEY, ROW_TITLE)
        .subtitle("Open the detail")
        .build(t)
        .matched(CARD_ID)
        .on_press_tx(move |s: &mut S, tx: &mut Tx| {
            lens(s).open = true;
            tx.haptic(Haptic::Selection);
        })
}

pub fn page<S: 'static>(t: &Tokens, d: &Detail, lens: fn(&mut S) -> &mut Detail) -> El {
    let space = &t.layout.space;
    let back = ButtonProps::new(BACK_KEY, BACK_LABEL)
        .kind(ButtonKind::Secondary)
        .view(t, move |s: &mut S| lens(s).open = false);
    let card = col()
        .key(CARD_KEY)
        .matched(CARD_ID)
        .fill(t.kit.c.layer_01)
        .radius(CARD_RADIUS)
        .padding(space.lg)
        .gap(space.sm)
        .child(text(ROW_TITLE).font(t.kit.ty.ui).color(t.kit.c.text_base))
        .child(
            text("Swipe from the left edge to go back.")
                .font(t.kit.ty.small)
                .color(t.kit.c.text_muted),
        );
    let motion = if d.dragging() {
        Anim::INSTANT
    } else {
        Anim::from(t.motion.reflow)
    };
    col()
        .key(PAGE_KEY)
        .w_full()
        .h_full()
        .gap(space.md)
        .offset(d.drag, 0.0)
        .offset_motion(motion)
        .child(back)
        .child(card)
}

pub fn back_swipe<S: 'static>(t: &Tokens, root: El, lens: fn(&mut S) -> &mut Detail) -> El {
    let settle = return_spring(t, Return::Settle);
    let fling = return_spring(t, Return::Fling);
    root.on_edge_drag(
        SwipeEdge::Left,
        EDGE_WIDTH,
        move |s: &mut S, g: &mut Drag, tx: &mut Tx| {
            let detail = lens(s);
            match g.phase {
                Phase::Down => detail.track(0.0, Instant::now()),
                Phase::Move => detail.track(g.dx, Instant::now()),
                Phase::Up => {
                    if let Release::Close { velocity } = detail.release(g.w, g.cancelled()) {
                        tx.motion(match return_for(velocity) {
                            Return::Settle => settle,
                            Return::Fling => fling,
                        });
                        tx.haptic(Haptic::Impact(ImpactStrength::Light));
                    }
                },
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_long_drag_closes_and_a_short_one_stays() {
        let t0 = Instant::now();
        let mut d = Detail {
            open: true,
            ..Detail::default()
        };
        d.track(0.0, t0);
        d.track(60.0, t0 + Duration::from_millis(200));
        assert_eq!(d.release(360.0, false), Release::Stay);
        assert!(d.open);
        d.track(0.0, t0);
        d.track(200.0, t0 + Duration::from_millis(400));
        assert!(matches!(d.release(360.0, false), Release::Close { .. }));
        assert!(!d.open);
    }

    #[test]
    fn a_fling_closes_at_any_distance_and_a_cancel_never_does() {
        let t0 = Instant::now();
        let mut d = Detail {
            open: true,
            ..Detail::default()
        };
        d.track(0.0, t0);
        d.track(40.0, t0 + Duration::from_millis(20));
        let Release::Close { velocity } = d.release(360.0, false) else {
            panic!("a 2000 pt/s fling closes");
        };
        assert!(velocity > FLING_SPEED);
        let mut d = Detail {
            open: true,
            ..Detail::default()
        };
        d.track(300.0, t0);
        assert_eq!(d.release(360.0, true), Release::Stay);
        assert!(d.open);
    }

    #[test]
    fn only_a_fling_takes_the_quick_spring() {
        assert_eq!(return_for(0.0), Return::Settle);
        assert_eq!(return_for(FLING_SPEED + 1.0), Return::Fling);
    }
}
