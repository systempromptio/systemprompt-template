//! A shape's frame in slide units (EMU, as the deck stores it), the move
//! and resize a grip makes, the snap to the slide's and the other shapes'
//! edges and centres, and the scale between slide units and points.

// Why: the slide's size in slide units as core's deck declares it, and the
// least side a resize leaves a shape (a quarter inch).
pub const SLIDE_WIDTH: i64 = 12_192_000;
pub const SLIDE_HEIGHT: i64 = 6_858_000;
pub const MIN_SIDE: i64 = 228_600;

/// A shape's position and size in slide units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the deck view's shape frame; ui-views links no drive/files deck
pub struct DeckFrame {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
}

/// Which grip a drag holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameHandle {
    Move,
    Resize,
}

// Why: a move keeps the shape on the slide; a resize keeps the least side
// and the slide's far edges, as the web stage does.
#[must_use]
pub fn next_frame(start: DeckFrame, handle: FrameHandle, dx: i64, dy: i64) -> DeckFrame {
    match handle {
        FrameHandle::Move => DeckFrame {
            x: (start.x + dx).clamp(0, (SLIDE_WIDTH - start.w).max(0)),
            y: (start.y + dy).clamp(0, (SLIDE_HEIGHT - start.h).max(0)),
            ..start
        },
        FrameHandle::Resize => DeckFrame {
            w: (start.w + dx).clamp(MIN_SIDE, (SLIDE_WIDTH - start.x).max(MIN_SIDE)),
            h: (start.h + dy).clamp(MIN_SIDE, (SLIDE_HEIGHT - start.y).max(MIN_SIDE)),
            ..start
        },
    }
}

// Why: the lines a dragged edge or centre pulls to: the slide's edges and
// centre, and each other shape's.
fn lines(guides: &[DeckFrame], across: bool) -> Vec<i64> {
    let (far, mid) = if across {
        (SLIDE_WIDTH, SLIDE_WIDTH / 2)
    } else {
        (SLIDE_HEIGHT, SLIDE_HEIGHT / 2)
    };
    let mut out = vec![0, mid, far];
    for g in guides {
        let (at, len) = if across { (g.x, g.w) } else { (g.y, g.h) };
        out.extend([at, at + len / 2, at + len]);
    }
    out
}

// Why: the shift that brings the nearest of `points` onto a line within
// `tolerance`, if any does.
fn pull(points: &[i64], lines: &[i64], tolerance: i64) -> i64 {
    let mut best: Option<i64> = None;
    for p in points {
        for l in lines {
            let shift = l - p;
            if shift.abs() <= tolerance && best.is_none_or(|b| shift.abs() < b.abs()) {
                best = Some(shift);
            }
        }
    }
    best.unwrap_or(0)
}

#[must_use]
pub fn snap(
    frame: DeckFrame,
    handle: FrameHandle,
    guides: &[DeckFrame],
    tolerance: i64,
) -> DeckFrame {
    let (xs, ys) = (lines(guides, true), lines(guides, false));
    match handle {
        FrameHandle::Move => {
            let dx = pull(
                &[frame.x, frame.x + frame.w / 2, frame.x + frame.w],
                &xs,
                tolerance,
            );
            let dy = pull(
                &[frame.y, frame.y + frame.h / 2, frame.y + frame.h],
                &ys,
                tolerance,
            );
            next_frame(frame, FrameHandle::Move, dx, dy)
        },
        FrameHandle::Resize => {
            let dw = pull(&[frame.x + frame.w], &xs, tolerance);
            let dh = pull(&[frame.y + frame.h], &ys, tolerance);
            next_frame(frame, FrameHandle::Resize, dw, dh)
        },
    }
}

/// Points per slide unit for a stage of a given size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeckScale(f32);

impl DeckScale {
    // Why: the largest slide that fits the room, its aspect kept.
    #[must_use]
    pub fn fit(width: f32, height: f32) -> Self {
        let across = width.max(0.0) / SLIDE_WIDTH as f32;
        let down = height.max(0.0) / SLIDE_HEIGHT as f32;
        Self(across.min(down))
    }

    #[must_use]
    pub fn points(self, units: i64) -> f32 {
        units as f32 * self.0
    }

    #[must_use]
    pub fn units(self, points: f32) -> i64 {
        if self.0 <= 0.0 {
            return 0;
        }
        (points / self.0).round() as i64
    }
}

// Why: a picture placed at half the slide at most, its aspect kept, centred,
// as the web deck places an upload.
#[must_use]
pub fn fitted_image(pixels_w: u32, pixels_h: u32) -> DeckFrame {
    let (pw, ph) = (f64::from(pixels_w.max(1)), f64::from(pixels_h.max(1)));
    let scale = ((SLIDE_WIDTH as f64 / 2.0) / pw).min((SLIDE_HEIGHT as f64 / 2.0) / ph);
    let (w, h) = ((pw * scale).round() as i64, (ph * scale).round() as i64);
    DeckFrame {
        x: (SLIDE_WIDTH - w) / 2,
        y: (SLIDE_HEIGHT - h) / 2,
        w,
        h,
    }
}
