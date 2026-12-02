//! The grid's own scroll on both axes: the offset a wheel moves, the cell
//! under a point, the window of lines in view and the glide that keeps the
//! active cell in it. The grid draws only that window.

use super::selection::GridPos;
use super::state::SheetState;

// Why: lines drawn past each edge of the view, so a scroll step finds them
// already built; columns are taken in blocks so a sideways scroll within a
// block keeps every row's build.
pub(crate) const OVERSCAN: usize = 2;
pub(crate) const COLUMN_BLOCK: usize = 8;

// Why: the lines in view plus the overscan, end exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GridWindow {
    pub(crate) rows: (usize, usize),
    pub(crate) cols: (usize, usize),
}

impl SheetState {
    pub(crate) fn set_viewport(&mut self, w: f32, h: f32) {
        if (self.viewport[0] - w).abs() > f32::EPSILON
            || (self.viewport[1] - h).abs() > f32::EPSILON
        {
            self.viewport = [w, h];
            self.scroll_by(0.0, 0.0);
        }
    }

    pub fn scroll_by(&mut self, dx: f32, dy: f32) {
        let (Some(rows), Some(cols)) = (self.track(0), self.track(1)) else {
            return;
        };
        let max_x = (cols.total() - self.viewport[0]).max(0.0);
        let max_y = (rows.total() - self.viewport[1]).max(0.0);
        self.scroll = [
            (self.scroll[0] + dx).clamp(0.0, max_x),
            (self.scroll[1] + dy).clamp(0.0, max_y),
        ];
    }

    #[must_use]
    pub const fn scroll(&self) -> [f32; 2] {
        self.scroll
    }

    // Why: a point inside the cell area, in its own points, to the cell
    // drawn there.
    pub(crate) fn cell_at(&self, x: f32, y: f32) -> GridPos {
        let row = self.track(0).map_or(0, |t| t.at(y + self.scroll[1]));
        let col = self.track(1).map_or(0, |t| t.at(x + self.scroll[0]));
        GridPos { row, col }
    }

    pub(crate) fn reveal(&mut self, pos: GridPos) {
        let (Some(rows), Some(cols)) = (self.track(0), self.track(1)) else {
            return;
        };
        let fit = |start: f32, size: f32, now: f32, view: f32| {
            if start < now {
                start
            } else if start + size > now + view {
                start + size - view
            } else {
                now
            }
        };
        let x = fit(
            cols.start(pos.col),
            cols.size(pos.col),
            self.scroll[0],
            self.viewport[0],
        );
        let y = fit(
            rows.start(pos.row),
            rows.size(pos.row),
            self.scroll[1],
            self.viewport[1],
        );
        self.scroll = [x.max(0.0), y.max(0.0)];
    }

    pub(crate) fn window(&self) -> GridWindow {
        let (Some(rows), Some(cols)) = (self.track(0), self.track(1)) else {
            return GridWindow {
                rows: (0, 0),
                cols: (0, 0),
            };
        };
        let [sx, sy] = self.scroll;
        let [w, h] = self.viewport;
        let r0 = rows.at(sy).saturating_sub(OVERSCAN);
        let r1 = (rows.at(sy + h) + OVERSCAN + 1).min(rows.count());
        let first = cols.at(sx);
        let c0 = first / COLUMN_BLOCK * COLUMN_BLOCK;
        let last = cols.at(sx + w) + 1;
        let c1 = (last.div_ceil(COLUMN_BLOCK) * COLUMN_BLOCK).min(cols.count());
        GridWindow {
            rows: (r0, r1),
            cols: (c0, c1),
        }
    }
}
