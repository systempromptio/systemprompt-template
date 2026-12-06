//! How a size class presents the regions beside the chat (narrow mode).
//! At Compact a side region (the sidebar, a destination's details) is a
//! full-screen layer over the chat rather than a column beside it, a
//! destination's sub-navigation is a select rather than a segmented row, and
//! a details drawer is a bottom sheet taking most of the window's height
//! under the surface corner. The chat column fills the width at every class;
//! only its neighbours change.

use super::SizeClass;
use crate::theme::Tokens;

// Why: the share of the window's height a bottom sheet takes, leaving a
// strip of the chat above it so the person still sees where they are.
pub const SHEET_SHARE: f32 = 0.86;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SideRegion {
    Column,
    Layer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubNav {
    Segmented,
    Select,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetailsAt {
    Drawer,
    Sheet,
}

impl SizeClass {
    #[must_use]
    pub const fn side_region(self) -> SideRegion {
        match self {
            Self::Compact => SideRegion::Layer,
            Self::Regular | Self::Wide => SideRegion::Column,
        }
    }

    #[must_use]
    pub const fn sub_nav(self) -> SubNav {
        match self {
            Self::Compact => SubNav::Select,
            Self::Regular | Self::Wide => SubNav::Segmented,
        }
    }

    #[must_use]
    pub const fn details_at(self) -> DetailsAt {
        match self {
            Self::Compact => DetailsAt::Sheet,
            Self::Regular | Self::Wide => DetailsAt::Drawer,
        }
    }

    // Why: a side region laid over the chat covers the whole window's
    // width; beside the chat it keeps its own measure (None).
    #[must_use]
    pub const fn side_width(self, window_width: f32) -> Option<f32> {
        match self.side_region() {
            SideRegion::Layer => Some(window_width),
            SideRegion::Column => None,
        }
    }

    #[must_use]
    pub fn sheet_height(window_height: f32) -> f32 {
        window_height * SHEET_SHARE
    }

    // Why: the sheet's top corners: the large surface corner of the theme,
    // the bottom corners square on the window's edge.
    #[must_use]
    pub const fn sheet_corners(t: &Tokens) -> [f32; 4] {
        let r = t.layout.surface_radius;
        let none = t.layout.radius_none;
        [r, r, none, none]
    }
}

#[cfg(test)]
mod tests {
    use super::{DetailsAt, SideRegion, SubNav};
    use crate::size_class::SizeClass;

    #[test]
    fn only_compact_lays_its_neighbours_over_the_chat() {
        assert_eq!(SizeClass::Compact.side_region(), SideRegion::Layer);
        assert_eq!(SizeClass::Regular.side_region(), SideRegion::Column);
        assert_eq!(SizeClass::Wide.side_region(), SideRegion::Column);
        assert_eq!(SizeClass::Compact.sub_nav(), SubNav::Select);
        assert_eq!(SizeClass::Regular.sub_nav(), SubNav::Segmented);
        assert_eq!(SizeClass::Compact.details_at(), DetailsAt::Sheet);
        assert_eq!(SizeClass::Compact.side_width(390.0), Some(390.0));
        assert_eq!(SizeClass::Regular.side_width(900.0), None);
    }
}
