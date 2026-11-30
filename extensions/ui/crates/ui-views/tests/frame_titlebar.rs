// The toolbar row's tree: regions, labels and states, in every brand and
// scheme. Chrome carries no path, no sync words and no key hints; names and
// keys are in tooltips.

use systemprompt_screens::governance::{Fix, SyncLine};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass, title_bar_height};

use crate::common::{
    DESKTOP, FAILED, Host, LONG, PHONE, Run, TOUCH, assert_focus_in_visual_order, assert_labelled,
    assert_still, find, has, height, matrix, run, titlebar_view, width,
};

#[test]
fn with_the_sidebar_hidden_the_bar_carries_toggle_and_sync() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.open = false;
        let rt = run(host, titlebar_view, DESKTOP);
        assert_still(&rt);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        assert_eq!(find(&rt, "titlebar").role, "banner");
        assert_eq!(
            find(&rt, "project-switcher").label.as_deref(),
            Some("enterprise-demo")
        );
        assert_eq!(find(&rt, "toggle-sidebar").expanded, Some(false));
        assert_eq!(find(&rt, "sync").label.as_deref(), Some("Synced 5 min ago"));
        assert!(!has(&rt, "sync-fix"));
    }
    let rt = run(
        Host::new(crate::common::BRAND, false),
        titlebar_view,
        DESKTOP,
    );
    assert!(
        !has(&rt, "sync"),
        "the open sidebar's foot carries the sync state"
    );
    let toggle = find(&rt, "toggle-sidebar");
    assert_eq!(toggle.expanded, Some(true));
    assert!(
        toggle.path.contains("titlebar-brand"),
        "over the sidebar the toggle is in the bar's brand slot: {}",
        toggle.path
    );
}

// One row of the caption's height on a desktop window, whose controls are a
// tool's 28 to 32 pt and never the 44 pt touch minimum a brand declares.
#[test]
fn the_desktop_bar_is_one_compact_row() {
    for (brand, dark) in matrix() {
        for open in [true, false] {
            let mut host = Host::new(brand, dark);
            host.open = open;
            host.selected = Some(0);
            host.header = Some(host.ready(0));
            let want = title_bar_height(host.tokens());
            // The bar is measured in the frame: a view's root fills the window.
            let rt = run(host, crate::common::frame_view, DESKTOP);
            let bar = find(&rt, "titlebar");
            assert!(
                (height(&bar) - want).abs() < 0.5,
                "{} {dark} open {open}: bar is {}",
                brand.id(),
                height(&bar)
            );
            for key in ["toggle-sidebar", "project-switcher"] {
                let e = find(&rt, key);
                assert!(
                    height(&e) <= 32.5 && e.rect[1] >= bar.rect[1] - 0.5,
                    "{} {key} is {:?}",
                    brand.id(),
                    e.rect
                );
            }
        }
    }
}

// Over the sidebar's column the bar carries the brand mark, the product's
// name and the toggle, a step clear of the window's leading buttons; with
// the sidebar hidden the slot takes no width and the toggle leads the row.
#[test]
fn the_brand_rides_the_bar_over_the_sidebar() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let rt = run(host, titlebar_view, DESKTOP);
        let slot = find(&rt, "titlebar-brand");
        assert!((width(&slot) - t.layout.sidebar_width).abs() < 0.5);
        assert_eq!(slot.fill, t.kit.c.layer_01, "the sidebar's panel");
        let mark = find(&rt, "brand-mark");
        let lead = t.layout.row_tall + t.layout.space.sm;
        assert!((mark.rect[0] - lead).abs() < 0.5, "mark at {:?}", mark.rect);
        assert_eq!(
            find(&rt, "product-name").text.as_deref(),
            Some("systemprompt")
        );
        let toggle = find(&rt, "toggle-sidebar");
        assert!(toggle.rect[0] + width(&toggle) <= slot.rect[0] + width(&slot) + 0.5);
        assert!(find(&rt, "project-switcher").rect[0] >= slot.rect[0] + width(&slot) - 0.5);
        let mut host = Host::new(brand, dark);
        host.open = false;
        let rt = run(host, titlebar_view, DESKTOP);
        assert!(width(&find(&rt, "titlebar-brand")) < 0.5);
        assert!(!has(&rt, "brand-mark"));
        assert!(find(&rt, "toggle-sidebar").rect[0] >= t.layout.row_tall - 0.5);
    }
    let mut host = Host::new(crate::common::BRAND, false);
    host.size = SizeClass::Compact;
    let rt = run(host, titlebar_view, PHONE);
    assert!(
        !has(&rt, "titlebar-brand"),
        "a phone's drawer carries the brand"
    );
}

#[test]
fn no_project_offers_to_open_one() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.project = None;
    let rt = run(host, titlebar_view, DESKTOP);
    let switcher = find(&rt, "project-switcher");
    assert_eq!(switcher.label.as_deref(), Some("No project"));
    assert_eq!(switcher.description.as_deref(), Some("Open a folder"));
    assert!(!has(&rt, "project-directory"));
}

#[test]
fn signed_out_shows_no_sync_state() {
    let mut host = Host::new(crate::common::BRAND, true);
    host.signed_in = false;
    host.open = false;
    let rt = run(host, titlebar_view, DESKTOP);
    assert!(!has(&rt, "sync") && !has(&rt, "signed-out"));
}

#[test]
fn sync_failure_names_its_cause_and_a_retry() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.sync = FAILED;
        host.open = false;
        let mut rt = run(host, titlebar_view, DESKTOP);
        let sync = find(&rt, "sync");
        assert!(
            sync.label
                .as_deref()
                .is_some_and(|l| l.contains("unreachable")),
            "{:?}",
            sync.label
        );
        assert_eq!(find(&rt, "sync-fix").label.as_deref(), Some("Retry"));
        assert!(
            sync.help
                .as_deref()
                .is_some_and(|h| h.contains("unreachable")),
            "the cause is the dot's tooltip, not words in the bar"
        );
        assert!(!has(&rt, "sync-cause") && !has(&rt, "sync-line"));
        Run::tap(&mut rt, "sync-fix");
        rt.frame(0.0);
        rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::FixSync(Fix::SyncNow)]));
    }
}

#[test]
fn syncing_holds_still() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.sync = SyncLine::Syncing;
    host.open = false;
    let rt = run(host, titlebar_view, DESKTOP);
    // The run dot is the window's one loop; the sync state is tone and words.
    assert!(find(&rt, "sync-dot").loop_phase.is_none());
}

#[test]
fn the_bar_names_the_project_without_its_path() {
    let mut host = Host::new(crate::common::BRAND, false);
    if let Some(project) = host.project.as_mut() {
        project.directory = std::path::PathBuf::from(format!(
            "/home/someone/{}/{}",
            LONG.replace(' ', "-"),
            LONG.replace(' ', "/")
        ));
    }
    let rt = run(host, titlebar_view, DESKTOP);
    assert!(!has(&rt, "project-directory"));
    assert!(
        rt.elements()
            .iter()
            .filter_map(|e| e.text.as_deref())
            .all(|t| !t.contains("/home/someone")),
        "no absolute path in chrome"
    );
    assert!(width(&find(&rt, "titlebar")) <= DESKTOP.0);
}

#[test]
fn controls_carry_their_name_and_keys_in_a_tooltip() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.open = false;
    let rt = run(host, titlebar_view, DESKTOP);
    for (key, name) in [
        ("toggle-sidebar", "Show sidebar"),
        ("toggle-inspector", "Show details"),
    ] {
        let e = find(&rt, key);
        assert!(
            e.help.as_deref().is_some_and(|h| h.contains(name)),
            "{key}: {:?}",
            e.help
        );
    }
}

#[test]
fn compact_meets_the_hit_target() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        host.sync = FAILED;
        let target = host.tokens().layout.min_hit_target.max(TOUCH);
        let rt = run(host, titlebar_view, PHONE);
        assert!(
            !has(&rt, "sync-banner"),
            "one toolbar row, no banner under it"
        );
        assert!(!has(&rt, "sync-line") && !has(&rt, "instance"));
        for key in ["toggle-sidebar", "project-switcher", "sync"] {
            let e = find(&rt, key);
            assert!(
                width(&e) >= target && height(&e) >= target,
                "{key} is {:?}",
                e.rect
            );
        }
        assert!(!has(&rt, "project-directory"));
        assert_focus_in_visual_order(&rt);
    }
}

#[test]
fn toggle_sends_its_intent() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.open = false;
    let mut rt = run(host, titlebar_view, DESKTOP);
    Run::tap(&mut rt, "toggle-sidebar");
    rt.frame(0.0);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::ToggleSidebar]));
}

// The Compact bar keeps 44 pt; the desktop bar does not.
#[test]
fn only_compact_takes_the_touch_minimum() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.open = false;
    let rt = run(host, crate::common::frame_view, DESKTOP);
    assert!(height(&find(&rt, "toggle-sidebar")) < TOUCH - 0.5);
    assert!(height(&find(&rt, "titlebar")) < TOUCH - 0.5);
}

// At Compact the home bar is the drawer toggle, the project, the sync dot
// and the palette opener: no way back at the root, no details to open, no
// sync words.
#[test]
fn compact_bar_is_the_toggle_the_project_and_the_dot() {
    {
        let mut host = Host::new(crate::common::BRAND, false);
        host.size = SizeClass::Compact;
        host.open = false;
        host.inspector_none = true;
        let rt = run(host, titlebar_view, PHONE);
        assert_eq!(
            find(&rt, "toggle-sidebar").label.as_deref(),
            Some("Show sidebar")
        );
        assert!(has(&rt, "project-switcher") && has(&rt, "sync-dot"));
        for gone in ["toggle-inspector", "sync-line", "project-directory"] {
            assert!(!has(&rt, gone), "{gone} is in the compact bar");
        }
        let stops: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.focusable && !e.exiting)
            .filter_map(|e| e.key)
            .collect();
        assert_eq!(
            stops,
            ["toggle-sidebar", "project-switcher", "sync", "open-palette"]
        );
        let dot = find(&rt, "sync");
        assert_eq!(dot.role, "button");
        assert!(
            dot.label
                .as_deref()
                .is_some_and(|l| l.starts_with("Synced"))
        );
        assert!(
            height(&dot) >= crate::common::TOUCH - 0.5 && width(&dot) >= crate::common::TOUCH - 0.5
        );
    }
}

#[test]
fn the_project_name_is_body_weight_and_the_instance_an_icon() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let rt = run(host, titlebar_view, DESKTOP);
        let name = find(&rt, "project-name");
        let rt = run(Host::new(brand, dark), crate::common::sidebar_view, DESKTOP);
        assert_eq!(
            name.text_style.map(|s| s.weight),
            Some(
                systemprompt_ui_components::typography::TextRole::Body
                    .style(
                        t,
                        systemprompt_ui_components::size_class::SizeClass::Regular
                    )
                    .weight
            )
        );
        let instance = find(&rt, "instance");
        assert_eq!(instance.role, "button");
        assert!(instance.text.is_none(), "an icon, named in its tooltip");
        assert!(instance.help.is_some());
    }
}
