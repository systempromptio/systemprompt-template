// The Drive page in each of its states at every size, brand and scheme:
// labelled, in reading order, touch-sized at Compact, still on its first
// frame; the tree's semantics; the skeleton standing where the rows land;
// and every state core's ScreenState names drawn.

use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_ui_views::drive::{
    DRIVE_KEY, DrivePage, DriveRead, PreviewBody, SYNC_KEY, TREE_KEY, entry_key,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_host::{DriveApp, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, fixture, has, matrix, run, sizes,
};

fn pages() -> Vec<DrivePage> {
    let ready = fixture::drive(DriveRead::Ready);
    let mut empty = ready.clone();
    empty.entries.clear();
    let mut partial = ready.clone();
    partial.more = true;
    let mut stale = fixture::drive(DriveRead::Offline {
        saved: Some("today at 08:40".to_owned()),
    });
    stale.sync = systemprompt_ui_views::drive::SyncProgress::default();
    let mut offline = fixture::drive(DriveRead::Offline { saved: None });
    offline.entries.clear();
    vec![
        fixture::drive(DriveRead::Loading),
        ready,
        empty,
        partial,
        stale,
        offline,
        fixture::drive(DriveRead::Failed {
            cause: "The instance did not answer".to_owned(),
        }),
        fixture::drive(DriveRead::Denied {
            rule: Some("drive.read: deny on unmanaged devices".to_owned()),
        }),
    ]
}

#[test]
fn every_core_screen_state_has_a_drawn_cell() {
    let covered: Vec<ScreenState> = pages().iter().map(ScreenStates::screen_state).collect();
    assert!(DrivePage::missing_cells(&covered).is_empty(), "{covered:?}");
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for page in pages() {
                let state = page.screen_state();
                let mut app = DriveApp::new(brand, dark, size);
                app.page = page;
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, DRIVE_KEY).role, "region");
                let key = match state {
                    ScreenState::Loading => "drive-loading",
                    ScreenState::Empty => "drive-empty",
                    ScreenState::Partial => "drive-more",
                    ScreenState::Error => "drive-retry",
                    ScreenState::Offline => "drive-offline",
                    ScreenState::Stale => TREE_KEY,
                    ScreenState::Denied => "drive-ask",
                    _ => SYNC_KEY,
                };
                assert!(has(&rt, key), "{state:?} draws {key}");
            }
        }
    }
}

#[test]
fn the_tree_says_level_open_and_selected() {
    let mut app = DriveApp::new(BRAND, false, SizeClass::Regular);
    app.page.selected = Some(systemprompt_ui_views::transcript::RowRef("msa".to_owned()));
    let rt = run(app, view, REGULAR, false);
    assert_eq!(find(&rt, TREE_KEY).role, "tree");
    let folder = find(&rt, &entry_key("contracts"));
    assert_eq!(
        (folder.role, folder.level, folder.expanded),
        ("treeitem", Some(1), Some(true))
    );
    let shut = find(&rt, &entry_key("design"));
    assert_eq!(shut.expanded, Some(false));
    let doc = find(&rt, &entry_key("msa"));
    assert_eq!((doc.level, doc.expanded), (Some(2), None));
    assert!(doc.item_selected);
    let label = doc.description.unwrap_or_default();
    assert!(
        label.contains("Modified 30 November 2026"),
        "absolute time in the label: {label}"
    );
    let failed = find(&rt, &entry_key("retry"))
        .description
        .unwrap_or_default();
    assert!(
        failed.contains("open in another program") && failed.contains("sync now"),
        "{failed}"
    );
}

#[test]
fn the_skeleton_stands_where_the_rows_land() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let mut loading = DriveApp::new(brand, dark, size);
            loading.page.read = DriveRead::Loading;
            let loading = run(loading, view, window, dark);
            let ready = run(DriveApp::new(brand, dark, size), view, window, dark);
            let placeholder = find(&loading, "drive-loading-row-0").rect;
            let first = find(&ready, &entry_key("contracts")).rect;
            assert!(
                (placeholder[1] - first[1]).abs() < 0.5,
                "{size:?}: no shift on arrival"
            );
            assert!(
                (placeholder[3] - first[3]).abs() < 0.5,
                "{size:?}: the same row height"
            );
        }
    }
}

#[test]
fn the_sync_says_plain_figures_and_fills_only_on_a_known_total() {
    let app = DriveApp::new(BRAND, false, SizeClass::Regular);
    let rt = run(app, view, REGULAR, false);
    let line = find(&rt, SYNC_KEY);
    assert_eq!(line.role, "status");
    assert!(line.label.unwrap_or_default().contains("12 of 40 items"));
    assert!(has(&rt, "sync-bar"));
    assert!(has(&rt, "sync-conflicts-roadmap-act"));
    let mut counting = DriveApp::new(BRAND, false, SizeClass::Regular);
    counting.page.sync.items_total = None;
    let rt = run(counting, view, REGULAR, false);
    assert!(!has(&rt, "sync-bar"), "no bar without a total");
    assert!(
        find(&rt, SYNC_KEY)
            .label
            .unwrap_or_default()
            .contains("12 items")
    );
}

#[test]
fn a_preview_says_plainly_when_there_is_no_body() {
    for (size, window) in sizes() {
        let mut app = DriveApp::new(BRAND, false, size);
        app.page.selected = Some(systemprompt_ui_views::transcript::RowRef("logo".to_owned()));
        app.page.preview = Some(fixture::preview("logo", PreviewBody::None));
        let rt = run(app, view, window, false);
        assert!(has(&rt, "preview-none"));
        assert_state(&rt, size);
        assert_eq!(find(&rt, "drive-preview-heading").role, "heading");
    }
}

#[test]
fn an_unadmitted_drive_says_why_in_one_line() {
    for (size, window) in sizes() {
        let mut app = DriveApp::new(BRAND, false, size);
        app.page.admission =
            DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted);
        let rt = run(app, view, window, false);
        let line = find(&rt, "drive-not-admitted");
        assert!(
            line.label
                .unwrap_or_default()
                .contains("no Drive extension")
        );
        assert!(!has(&rt, TREE_KEY) && !has(&rt, SYNC_KEY), "{size:?}");
    }
}
