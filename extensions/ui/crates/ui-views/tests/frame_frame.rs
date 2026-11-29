// The window frame's layout: the sidebar beside the main area, the gate over
// both, and the compact frame's single column.

use systemprompt_ui_views::frame::SizeClass;

use crate::common::{
    BRAND, DESKTOP, Host, PHONE, assert_focus_in_visual_order, assert_still, find, frame_view, has,
    matrix, run, width,
};

#[test]
fn the_sidebar_sits_beside_the_main_area() {
    for (brand, dark) in matrix() {
        let rt = run(Host::new(brand, dark), frame_view, DESKTOP);
        assert_still(&rt);
        assert_focus_in_visual_order(&rt);
        let (bar, sidebar, main) = (
            find(&rt, "titlebar"),
            find(&rt, "sidebar"),
            find(&rt, "main"),
        );
        assert!(
            sidebar.rect[1] >= bar.rect[1] + bar.rect[3] - 0.5,
            "the sidebar sits under the title bar"
        );
        assert!(
            main.rect[0] >= sidebar.rect[0] + sidebar.rect[2] - 0.5,
            "the main area sits after the sidebar"
        );
    }
}

#[test]
fn collapsed_the_sidebar_takes_no_width() {
    let mut host = Host::new(BRAND, false);
    host.open = false;
    let rt = run(host, frame_view, DESKTOP);
    assert!(width(&find(&rt, "sidebar")) < 0.5);
    assert!((width(&find(&rt, "main")) - DESKTOP.0).abs() < 0.5);
}

#[test]
fn the_gate_covers_everything_under_the_title_bar() {
    let mut host = Host::new(BRAND, true);
    host.gated = true;
    let rt = run(host, frame_view, DESKTOP);
    assert!(has(&rt, "gate") && has(&rt, "titlebar"));
    assert!(!has(&rt, "sidebar") && !has(&rt, "main"));
}

#[test]
fn compact_shows_the_sidebar_or_the_main_area() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let rt = run(host, frame_view, PHONE);
    assert!(has(&rt, "sidebar") && !has(&rt, "main"));
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    host.open = false;
    let rt = run(host, frame_view, PHONE);
    assert!(has(&rt, "main"));
}

#[test]
fn size_class_follows_the_width() {
    assert_eq!(SizeClass::from_width(DESKTOP.0), SizeClass::Regular);
    assert_eq!(SizeClass::from_width(PHONE.0), SizeClass::Compact);
}
