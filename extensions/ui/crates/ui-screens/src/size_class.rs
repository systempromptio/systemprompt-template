//! The size class a screen lays itself out for, read from the width of the
//! area it draws in.
//!
//! One view function renders every class; the class only picks among its
//! layouts. Under `COMPACT_BELOW` points is compact (one
//! column, the sidebar as an overlay); from `WIDE_FROM` is wide (room for a
//! side panel). A width that is not a number is compact, the layout that fits
//! anything.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

pub const COMPACT_BELOW: f32 = 600.0;

pub const WIDE_FROM: f32 = 1200.0;

/// How much horizontal room a screen has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SizeClass {
    Compact,
    Regular,
    Wide,
}

impl SizeClass {
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        if width.is_nan() || width < COMPACT_BELOW {
            Self::Compact
        } else if width < WIDE_FROM {
            Self::Regular
        } else {
            Self::Wide
        }
    }

    #[must_use]
    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }
}
