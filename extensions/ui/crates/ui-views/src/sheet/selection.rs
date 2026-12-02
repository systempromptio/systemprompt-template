//! The one selection the grid, the formula bar and the clipboard read: an
//! anchor where the range began and a head, the active cell, where it ends.

/// A cell's place: zero-based row and column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct GridPos {
    pub row: usize,
    pub col: usize,
}

/// A rectangle of cells, both ends inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridRange {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
}

impl GridRange {
    #[must_use]
    pub const fn contains(&self, row: usize, col: usize) -> bool {
        row >= self.top && row <= self.bottom && col >= self.left && col <= self.right
    }

    pub fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        (self.top..=self.bottom).flat_map(move |r| (self.left..=self.right).map(move |c| (r, c)))
    }
}

/// Which way a key moves the active cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GridStep {
    Up,
    Down,
    Left,
    Right,
}

impl GridStep {
    const fn delta(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }
}

/// The grid's selection: the anchor and the head.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GridSelection {
    pub anchor: GridPos,
    pub head: GridPos,
}

impl GridSelection {
    pub(crate) const fn set(&mut self, head: GridPos, extend: bool) {
        self.head = head;
        if !extend {
            self.anchor = head;
        }
    }

    pub(crate) fn step(&mut self, step: GridStep, extend: bool, bounds: (usize, usize)) {
        let (down, across) = step.delta();
        let moved = |from: usize, by: isize, len: usize| {
            from.saturating_add_signed(by).min(len.saturating_sub(1))
        };
        let head = GridPos {
            row: moved(self.head.row, down, bounds.0),
            col: moved(self.head.col, across, bounds.1),
        };
        self.set(head, extend);
    }

    pub(crate) fn clamp(&mut self, extent: (usize, usize)) {
        let fit = |p: GridPos| GridPos {
            row: p.row.min(extent.0.saturating_sub(1)),
            col: p.col.min(extent.1.saturating_sub(1)),
        };
        self.anchor = fit(self.anchor);
        self.head = fit(self.head);
    }

    #[must_use]
    pub fn range(&self) -> GridRange {
        GridRange {
            top: self.anchor.row.min(self.head.row),
            left: self.anchor.col.min(self.head.col),
            bottom: self.anchor.row.max(self.head.row),
            right: self.anchor.col.max(self.head.col),
        }
    }
}

// Why: the spreadsheet's column letters, A to Z then AA on, base 26 with no
// zero digit.
#[must_use]
pub fn column_name(index: usize) -> String {
    let mut out = Vec::new();
    let mut n = index + 1;
    while n > 0 {
        let r = (n - 1) % 26;
        out.push(char::from(b'A' + r as u8));
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

#[must_use]
pub fn cell_ref(pos: GridPos) -> String {
    format!("{}{}", column_name(pos.col), pos.row + 1)
}
