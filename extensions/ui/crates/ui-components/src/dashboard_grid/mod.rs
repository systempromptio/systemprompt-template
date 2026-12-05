//! A dashboard grid: blocks laid out one level deep.
//!
//! Each cell spans one track, two or the whole row. Cells are placed in
//! order, a row filling until the next cell would not fit, so the order a
//! person reads is the order they were given. The number of tracks follows
//! the size class: one at Compact, two at Regular, three at Wide.

mod strings;
mod view;

use crate::size_class::SizeClass;
use crate::theme::rune::El;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Span {
    #[default]
    One,
    Two,
    Full,
}

impl Span {
    // Why: a span is never wider than the grid, so Two on one track is one.
    const fn width(self, tracks: usize) -> usize {
        match self {
            Self::One => 1,
            Self::Two if tracks < 2 => tracks,
            Self::Two => 2,
            Self::Full => tracks,
        }
    }
}

pub struct GridCell {
    pub key: String,
    pub title: Option<String>,
    pub span: Span,
    pub body: El,
}

pub struct DashboardGrid {
    pub key: String,
    pub cells: Vec<GridCell>,
}

crate::opaque_debug!(GridCell);
crate::opaque_debug!(DashboardGrid);

impl DashboardGrid {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            cells: Vec::new(),
        }
    }

    #[must_use]
    pub fn cell(mut self, cell: GridCell) -> Self {
        self.cells.push(cell);
        self
    }

    #[must_use]
    pub const fn tracks(size: SizeClass) -> usize {
        match size {
            SizeClass::Compact => 1,
            SizeClass::Regular => 2,
            SizeClass::Wide => 3,
        }
    }

    // Why: the indexes of the cells in each row, in order; a row closes when
    // the next cell does not fit in what is left of it.
    #[must_use]
    pub fn place(spans: &[Span], tracks: usize) -> Vec<Vec<usize>> {
        let tracks = tracks.max(1);
        let mut rows = Vec::new();
        let mut line = Vec::new();
        let mut used = 0;
        for (index, span) in spans.iter().enumerate() {
            let width = span.width(tracks);
            if used + width > tracks {
                rows.push(std::mem::take(&mut line));
                used = 0;
            }
            line.push(index);
            used += width;
        }
        if !line.is_empty() {
            rows.push(line);
        }
        rows
    }
}
