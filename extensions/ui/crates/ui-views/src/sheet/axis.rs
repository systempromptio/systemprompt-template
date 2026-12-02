//! One axis of the grid: how many lines it has, the size most lines take
//! and the lines resized away from it, so a position finds its line without
//! a walk over every line.

use std::collections::BTreeMap;

// Why: the lines of one axis and their sizes in points.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Track {
    base: f32,
    count: usize,
    sizes: BTreeMap<usize, f32>,
}

impl Track {
    pub(crate) const fn new(base: f32, count: usize) -> Self {
        Self {
            base,
            count,
            sizes: BTreeMap::new(),
        }
    }

    pub(crate) const fn count(&self) -> usize {
        self.count
    }

    pub(crate) fn size(&self, i: usize) -> f32 {
        self.sizes.get(&i).copied().unwrap_or(self.base)
    }

    pub(crate) fn start(&self, i: usize) -> f32 {
        let extra: f32 = self.sizes.range(..i).map(|(_, s)| s - self.base).sum();
        (i as f32).mul_add(self.base, extra)
    }

    pub(crate) fn total(&self) -> f32 {
        self.start(self.count)
    }

    // Why: the line under `pos`, walking only the resized lines; uniform
    // runs between them are divided, not stepped.
    pub(crate) fn at(&self, pos: f32) -> usize {
        let last = self.count.saturating_sub(1);
        if pos <= 0.0 {
            return 0;
        }
        let mut from: usize = 0;
        let mut origin: f32 = 0.0;
        for (&i, &s) in &self.sizes {
            let here = ((i - from) as f32).mul_add(self.base, origin);
            if pos < here {
                break;
            }
            if pos < here + s {
                return i.min(last);
            }
            from = i + 1;
            origin = here + s;
        }
        let steps = ((pos - origin) / self.base).floor().max(0.0) as usize;
        (from + steps).min(last)
    }

    pub(crate) fn resize(&mut self, i: usize, size: f32, least: f32) {
        let size = size.max(least);
        if (size - self.base).abs() < f32::EPSILON {
            self.sizes.remove(&i);
        } else {
            self.sizes.insert(i, size);
        }
    }

    pub(crate) fn set_count(&mut self, count: usize) {
        self.count = count;
        self.sizes.retain(|i, _| *i < count);
    }

    pub(crate) fn shift(&mut self, at: usize, insert: bool) {
        let sizes = std::mem::take(&mut self.sizes);
        self.sizes = sizes
            .into_iter()
            .filter_map(|(i, s)| super::model::shifted(i, at, insert).map(|i| (i, s)))
            .collect();
        self.count = if insert {
            self.count + 1
        } else {
            self.count.saturating_sub(1).max(1)
        };
    }
}
