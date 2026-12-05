//! Stat tiles: a row of measures laid out in as many columns as the size
//! class allows.
//!
//! Each tile is a card holding a label, a value with an optional unit and an
//! optional change chip. The chip's colour says whether the change is good,
//! never which way it went.

mod strings;
mod view;

use strings::StatTilesWords;

use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

/// Which way a measure moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

impl Trend {
    #[must_use]
    pub const fn of(change: f64) -> Self {
        if change > 0.0 {
            Self::Up
        } else if change < 0.0 {
            Self::Down
        } else {
            Self::Flat
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeltaTone {
    Good,
    Bad,
    Neutral,
}

impl DeltaTone {
    // Why: a rise is good only where higher is better, and no change is
    // neither good nor bad.
    #[must_use]
    pub const fn of(change: f64, higher_is_better: bool) -> Self {
        match (Trend::of(change), higher_is_better) {
            (Trend::Flat, _) => Self::Neutral,
            (Trend::Up, true) | (Trend::Down, false) => Self::Good,
            (Trend::Up, false) | (Trend::Down, true) => Self::Bad,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Delta {
    pub change: f64,
    pub shown: String,
    pub tone: DeltaTone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub key: String,
    pub label: String,
    pub value: String,
    pub unit: Option<String>,
    pub delta: Option<Delta>,
}

impl Tile {
    pub fn new(key: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value: value.into(),
            unit: None,
            delta: None,
        }
    }

    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    #[must_use]
    pub fn delta(mut self, delta: Delta) -> Self {
        self.delta = Some(delta);
        self
    }

    // Why: the value with its unit as the tile shows it.
    pub(crate) fn figure(&self) -> String {
        self.unit.as_ref().map_or_else(
            || self.value.clone(),
            |unit| format!("{} {unit}", self.value),
        )
    }

    // Why: the tile in one line for a reader: the label, then the figure and
    // the change, with a word for a change that is better or worse.
    #[must_use]
    pub fn summary(&self, locale: Locale) -> String {
        let mut parts = vec![self.figure()];
        if let Some(delta) = &self.delta {
            parts.push(delta.shown.clone());
            match delta.tone {
                DeltaTone::Good => parts.push(StatTilesWords::Better.text(locale).to_owned()),
                DeltaTone::Bad => parts.push(StatTilesWords::Worse.text(locale).to_owned()),
                DeltaTone::Neutral => {},
            }
        }
        format!("{}. {}", self.label, parts.join(", "))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatTiles {
    pub key: String,
    pub tiles: Vec<Tile>,
}

impl StatTiles {
    pub fn new(key: impl Into<String>, tiles: Vec<Tile>) -> Self {
        Self {
            key: key.into(),
            tiles,
        }
    }

    // Why: two across at Compact, three at Regular and four at Wide, never
    // more than there are tiles and never none.
    #[must_use]
    pub const fn columns(size: SizeClass, count: usize) -> usize {
        let most = match size {
            SizeClass::Compact => 2,
            SizeClass::Regular => 3,
            SizeClass::Wide => 4,
        };
        if count == 0 {
            1
        } else if count < most {
            count
        } else {
            most
        }
    }
}
