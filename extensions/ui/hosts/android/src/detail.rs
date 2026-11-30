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
/// The matched id the row and the detail card share.
pub const CARD_ID: &str = "inbox-card";
/// The width of the left-edge zone that starts the back drag, in points.
pub const EDGE_WIDTH: f32 = 24.0;
/// A release past this fraction of the page width closes the detail.
pub const CLOSE_FRACTION: f32 = 0.33;
/// A release faster than this, in points per second, closes it at any distance.
pub const FLING_SPEED: f32 = 800.0;
const RETURN_SLOWEST: f32 = 0.42;
const RETURN_FASTEST: f32 = 0.22;
const CARD_RADIUS: f32 = 12.0;

/// What a release did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Release {
    /// The detail closed; the flight home starts with this speed (points per second).
    Close { velocity: f32 },
    /// The page springs back to rest.
    Stay,
}

/// The detail page's state: open or not, and the drag in progress.
#[derive(Debug, Default)]
pub struct Detail {
    pub open: bool,
    /// The page's horizontal shift under the finger, in points.
    pub drag: f32,
    /// The drag's speed from its last two samples, in points per second.
    pub velocity: f32,
    pub closes: u32,
    sample: Option<(Instant, f32)>,
}

impl Detail {
    /// Whether a finger holds the page.
    pub const fn dragging(&self) -> bool {
        self.sample.is_some()
    }

    /// Follows the finger. Rune's `Drag` carries travel but no time or speed,
    /// so the speed is measured here from the wall clock between samples.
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

    /// Ends the drag on a page `width` points wide.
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

/// The spring the matched card flies home on: a faster release, a shorter
/// flight. Rune takes no initial velocity for a matched flight, so speed
/// shortens the spring instead.
pub fn return_spring(velocity: f32) -> Spring {
    let duration =
        (RETURN_SLOWEST - velocity.max(0.0) / 4000.0).clamp(RETURN_FASTEST, RETURN_SLOWEST);
    Spring::new(duration, 0.0)
}

/// The list row that opens the detail. It shares `CARD_ID` with the card.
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

/// The detail page, shifted by the drag. The swipe that closes it is
/// [`back_swipe`], on an ancestor that reaches the window's edge.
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
        Anim::from(Spring::new(RETURN_SLOWEST, 0.0))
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

/// Attaches the left-edge back swipe to `root`, which must span the window
/// so the edge zone is on its hit path.
pub fn back_swipe<S: 'static>(root: El, lens: fn(&mut S) -> &mut Detail) -> El {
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
                        tx.motion(return_spring(velocity));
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
    fn a_faster_release_flies_home_sooner() {
        assert!(return_spring(3000.0).duration < return_spring(0.0).duration);
        assert!((return_spring(1e6).duration - RETURN_FASTEST).abs() < f32::EPSILON);
    }
}
