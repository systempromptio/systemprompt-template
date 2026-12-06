//! The narrow window's measures (`DynWork`'s narrow.css): under the compact
//! breakpoint a side region covers the window's width, the details rise as
//! a bottom sheet whose share of the height is the theme's
//! `layout.sheet-share` and whose top corners are the surface corner, and
//! the sub-navigation is a select. Wider, nothing changes.

use systemprompt_ui_components::size_class::{DetailsAt, SideRegion, SizeClass, SubNav};
use systemprompt_ui_components::theme::{Embedded, UiTheme};

#[test]
fn the_sheet_takes_the_theme_s_share_of_the_height() {
    for brand in Embedded::ALL {
        let theme = UiTheme::embedded(brand);
        let t = theme.tokens(false);
        let share = t.layout.sheet_share;
        assert!(share > 0.5 && share < 1.0, "{}: {share}", brand.id());
        let height = SizeClass::sheet_height(t, 800.0);
        assert!(
            800.0f32.mul_add(-share, height).abs() < 0.01,
            "{}",
            brand.id()
        );
        assert!(height < 800.0, "a strip of the chat stays in view");
    }
}

#[test]
fn the_sheet_rounds_only_its_top_corners() {
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    let tokens = theme.tokens(false);
    let corners = SizeClass::sheet_corners(tokens);
    assert_eq!(corners[..2], [tokens.layout.surface_radius; 2]);
    assert_eq!(corners[2..], [tokens.layout.radius_none; 2]);
}

#[test]
fn only_under_the_breakpoint_do_the_neighbours_change() {
    let narrow = SizeClass::from_width(599.0);
    assert_eq!(narrow, SizeClass::Compact);
    assert_eq!(narrow.side_region(), SideRegion::Layer);
    assert_eq!(narrow.details_at(), DetailsAt::Sheet);
    assert_eq!(narrow.sub_nav(), SubNav::Select);
    assert_eq!(narrow.side_width(390.0), Some(390.0));
    for width in [600.0, 1280.0, 1600.0] {
        let size = SizeClass::from_width(width);
        assert_eq!(size.side_region(), SideRegion::Column);
        assert_eq!(size.details_at(), DetailsAt::Drawer);
        assert_eq!(size.sub_nav(), SubNav::Segmented);
        assert_eq!(size.side_width(width), None);
    }
}

#[test]
fn the_reading_measure_is_the_theme_s() {
    let theme = UiTheme::embedded(Embedded::Systemprompt);
    let t = theme.tokens(false);
    assert!((t.layout.reading_width - 680.0).abs() < 0.01);
}
