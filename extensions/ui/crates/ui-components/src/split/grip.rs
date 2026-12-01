//! A divider's drag while it is held, for a host that owns the side's width
//! and commits it only when the drag lets go. The drag follows the kit's
//! [`PaneState`] rules (whole points, clamped to the range, collapsed once
//! dragged under half the minimum, opened again by dragging back out); the
//! host reads [`WidthGrip::shown_width`] each frame and [`WidthGrip::end`]
//! once, on release.

use super::PaneState;

/// A held divider: the width it started at and where the drag has taken it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidthGrip {
    start: f32,
    pane: PaneState,
}

/// What a released drag asks of the host.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GripEnd {
    Unchanged,
    Width(f32),
    Collapsed,
}

impl WidthGrip {
    // Why: a press at `start` points wide on a side whose range is
    // `min`..=`max` and whose default is `default`.
    #[must_use]
    pub fn press(start: f32, min: f32, max: f32, default: f32) -> Self {
        let pane = PaneState::new(default).range(min, max).with_width(start);
        Self { start, pane }
    }

    // Why: the pointer is `travel` points past where the press began,
    // positive toward a wider side.
    pub fn follow(&mut self, travel: f32) {
        self.pane.drag_to(self.start + travel);
    }

    // Why: the width the side shows while held, 0 while collapsed.
    #[must_use]
    pub fn shown_width(&self) -> f32 {
        self.pane.shown_width()
    }

    #[must_use]
    pub fn end(self) -> GripEnd {
        if !self.pane.is_open() {
            return GripEnd::Collapsed;
        }
        let width = self.pane.width();
        if (width - self.start).abs() < 0.5 {
            GripEnd::Unchanged
        } else {
            GripEnd::Width(width)
        }
    }
}
