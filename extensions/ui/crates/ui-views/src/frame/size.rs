//! The size class a view lays itself out for, derived from the width it is
//! given. One small module so a later lane can move it into the component
//! crate unchanged.

use systemprompt_ui_components::theme::Tokens;

// Why: the width under which the frame stops showing the sidebar beside the
// main area. The theme declares no breakpoint yet; this one sits under the
// smallest desktop window the density criterion names (720 wide) and above a
// phone held upright.
const COMPACT_BELOW: f32 = 600.0;

/// Regular for a desktop window, Compact for a narrow window or a touch
/// screen: Compact rows and controls meet the theme's minimum hit target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SizeClass {
    #[default]
    Regular,
    Compact,
}

impl SizeClass {
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        if width < COMPACT_BELOW {
            Self::Compact
        } else {
            Self::Regular
        }
    }

    #[must_use]
    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }

    // Why: Regular rows use the theme's dense row; Compact rows meet its
    // minimum hit target.
    #[must_use]
    pub fn row_height(self, t: &Tokens) -> f32 {
        match self {
            Self::Regular => t
                .kit
                .metrics
                .popup_row
                .as_ref()
                .map_or(t.layout.min_hit_target, |row| row.height),
            Self::Compact => t.layout.min_hit_target,
        }
    }

    #[must_use]
    pub fn hit_target(self, t: &Tokens) -> f32 {
        match self {
            Self::Regular => self.row_height(t),
            Self::Compact => t.layout.min_hit_target,
        }
    }
}
