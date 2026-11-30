//! The size class a view lays itself out for, read once from the width it is
//! given: Compact (a phone, a narrow window), Regular (a desktop window) and
//! Wide (a large display with room for a third column).

use crate::theme::Tokens;

// Why: core's screen size classes (`systemprompt_harness::client::screen::size_class`)
// sit behind its client-screens feature, which links the engine, and the
// engine does not build for the phone targets; ui-views' size_class_parity
// test fails if these drift from core's.
pub const COMPACT_BELOW: f32 = 600.0;
pub const WIDE_FROM: f32 = 1200.0;

/// Compact rows and controls meet the theme's minimum hit target; Regular
/// and Wide use the dense desktop row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SizeClass {
    Compact,
    #[default]
    Regular,
    Wide,
}

impl SizeClass {
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        if width < COMPACT_BELOW {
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

    #[must_use]
    pub const fn is_wide(self) -> bool {
        matches!(self, Self::Wide)
    }

    // Why: A list row's height: the theme's dense row on Regular and Wide, its
    // minimum hit target on Compact.
    #[must_use]
    pub fn row_height(self, t: &Tokens) -> f32 {
        match self {
            Self::Regular | Self::Wide => t
                .kit
                .metrics
                .popup_row
                .map_or(t.layout.min_hit_target, |row| row.height),
            Self::Compact => t.layout.min_hit_target,
        }
    }

    // Why: The smallest side of anything pressable.
    #[must_use]
    pub fn hit_target(self, t: &Tokens) -> f32 {
        match self {
            Self::Regular | Self::Wide => self.row_height(t),
            Self::Compact => t.layout.min_hit_target,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SizeClass;

    #[test]
    fn widths_map_to_the_three_classes_at_their_edges() {
        assert_eq!(SizeClass::from_width(390.0), SizeClass::Compact);
        assert_eq!(SizeClass::from_width(599.9), SizeClass::Compact);
        assert_eq!(SizeClass::from_width(600.0), SizeClass::Regular);
        assert_eq!(SizeClass::from_width(1199.9), SizeClass::Regular);
        assert_eq!(SizeClass::from_width(1200.0), SizeClass::Wide);
    }
}
