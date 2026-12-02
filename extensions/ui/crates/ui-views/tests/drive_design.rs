// The Drive drawn to the one kit: status marks are the kit's chips, the
// offline empty state offers nothing it cannot do, the Compact sync tray
// folds to one line that opens, the path gives way by whole crumbs with
// the current folder whole, rows take the kit row's heights, and the
// preview keeps a reading measure.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]

use systemprompt_ui_views::drive::{DriveRead, PREVIEW_MEASURE, PreviewBody, entry_key};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::drive_host::{DriveApp, view};
use crate::views_support::{
    BRAND, COMPACT, REGULAR, WIDE, find, fixture, has, keys_with, run, tokens,
};

fn child(
    rt: &systemprompt_ui_views::components::theme::rune::Runtime<DriveApp>,
    parent: &str,
    key: &str,
) -> systemprompt_ui_views::components::theme::rune::ElementInfo {
    let root = find(rt, parent).path;
    rt.elements()
        .into_iter()
        .find(|e| e.path.starts_with(&root) && e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no {key} under {parent}"))
}

#[test]
fn a_status_mark_is_the_kits_pill_chip() {
    let rt = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let t = tokens(BRAND, false);
    for row in ["roadmap", "retry"] {
        let pill = child(&rt, &entry_key(row), "pill");
        assert!(
            pill.radius >= pill.rect[3] / 2.0 - 0.5,
            "{row}: a pill, not a box ({} on {})",
            pill.radius,
            pill.rect[3]
        );
        assert_ne!(
            pill.fill, t.kit.c.bg_accent,
            "{row}: no chip takes the accent"
        );
    }
}

#[test]
fn offline_with_nothing_saved_offers_no_browser_action() {
    for (size, window) in [(SizeClass::Compact, COMPACT), (SizeClass::Regular, REGULAR)] {
        let mut app = DriveApp::new(BRAND, false, size);
        app.page = fixture::drive(DriveRead::Offline { saved: None });
        app.page.entries.clear();
        let rt = run(app, view, window, false);
        assert!(has(&rt, "drive-empty"));
        assert!(
            !has(&rt, "drive-open-browser"),
            "{size:?}: no action offline"
        );
        assert_eq!(
            keys_with(&rt, "connection-strip").len(),
            1,
            "{size:?}: one strip"
        );
    }
}

#[test]
fn the_compact_sync_tray_folds_to_one_line_that_opens() {
    let app = DriveApp::new(BRAND, false, SizeClass::Compact);
    let mut rt = run(app, view, COMPACT, false);
    let toggle = find(&rt, "sync-issues-toggle");
    assert_eq!((toggle.role, toggle.expanded), ("button", Some(false)));
    assert!(!has(&rt, "sync-conflicts") && !has(&rt, "sync-failures"));
    assert!(has(&rt, "sync-problem-count"));
    let line = find(&rt, "sync-figures").rect;
    let pill = find(&rt, "sync-issues-toggle").rect;
    assert!(
        pill[0] + pill[2] <= line[0] + line[2] + 0.5,
        "the summary fits the line"
    );
    rt.update(|a, _| a.page.issues_open = true);
    rt.frame(0.0);
    assert_eq!(find(&rt, "sync-issues-toggle").expanded, Some(true));
    let resolve = find(&rt, "sync-conflicts-roadmap-act");
    let again = find(&rt, "sync-failures-retry-act");
    assert!(
        (resolve.rect[3] - again.rect[3]).abs() < 0.5
            && (resolve.rect[2] - again.rect[2]).abs() < 0.5
            && (resolve.rect[0] + resolve.rect[2] - again.rect[0] - again.rect[2]).abs() < 0.5,
        "Resolve and Sync again are one pair"
    );
    let regular = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert!(
        !has(&regular, "sync-issues-toggle"),
        "a desktop shows the rows"
    );
    assert!(has(&regular, "sync-conflicts"));
}

#[test]
fn the_path_gives_way_by_whole_crumbs() {
    let rt = run(
        DriveApp::new(BRAND, false, SizeClass::Compact),
        view,
        COMPACT,
        false,
    );
    assert!(has(&rt, "crumb-root") && has(&rt, "crumb-folded") && has(&rt, "crumb-work"));
    assert!(!has(&rt, "crumb-clients") && !has(&rt, "crumb-acme"));
    let folded = find(&rt, "crumb-folded").label.unwrap_or_default();
    assert!(
        folded.contains("Clients") && folded.contains("Acme"),
        "{folded}"
    );
    let names: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("crumb-") && e.text.is_some())
        .collect();
    assert!(names.iter().all(|e| !e.truncate), "no crumb name is cut");
    let rt = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    for key in ["crumb-root", "crumb-clients", "crumb-acme", "crumb-work"] {
        assert!(has(&rt, key), "{key} at Regular");
    }
}

#[test]
fn rows_take_the_kit_rows_heights_and_a_selection_fill() {
    let t = tokens(BRAND, false);
    let mut app = DriveApp::new(BRAND, false, SizeClass::Regular);
    app.page.selected = Some(RowRef("msa".to_owned()));
    let rt = run(app, view, REGULAR, false);
    let row = find(&rt, &entry_key("contracts"));
    assert!((row.rect[3] - SizeClass::Regular.row_height(t)).abs() < 0.5);
    assert_eq!(
        find(&rt, &entry_key("msa")).fill,
        t.colors.interaction_selected
    );
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("selection-rule")),
        "a selected row is its fill alone"
    );
    let rt = run(
        DriveApp::new(BRAND, false, SizeClass::Compact),
        view,
        COMPACT,
        false,
    );
    let row = find(&rt, &entry_key("contracts"));
    assert!(row.rect[3] + 0.5 >= t.layout.row_tall);
    let meta = child(&rt, &entry_key("contracts"), "modified");
    let size = meta.text_style.map_or(0.0, |s| s.size);
    assert!(size >= 13.0, "the meta line is legible on a phone: {size}");
}

#[test]
fn the_preview_keeps_a_reading_measure_at_wide() {
    let mut app = DriveApp::new(BRAND, false, SizeClass::Wide);
    app.page.selected = Some(RowRef("msa".to_owned()));
    app.page.preview = Some(fixture::preview("msa", fixture::markdown()));
    let rt = run(app, view, WIDE, false);
    assert!(find(&rt, "preview-measure").rect[2] <= PREVIEW_MEASURE + 0.5);
    let mut failed = DriveApp::new(BRAND, false, SizeClass::Regular);
    failed.page.preview = Some(fixture::preview(
        "msa",
        PreviewBody::Failed {
            cause: "The instance did not answer".to_owned(),
        },
    ));
    let rt = run(failed, view, REGULAR, false);
    assert_eq!(find(&rt, "preview-failed").role, "status");
}

#[test]
fn the_sidebar_holds_every_destination_in_the_one_order() {
    let ids: Vec<String> = fixture::destinations("drive")
        .into_iter()
        .map(|d| d.label)
        .collect();
    assert_eq!(
        ids,
        [
            "Approvals",
            "Inbox",
            "Schedules",
            "Drive",
            "Brain",
            "Settings"
        ]
    );
    let chosen: Vec<_> = fixture::destinations("brain")
        .into_iter()
        .filter(|d| d.selected)
        .map(|d| d.id)
        .collect();
    assert_eq!(chosen, ["brain"]);
}

#[test]
fn every_absolute_time_is_counted_back_from_the_fixtures_now() {
    assert_eq!(
        fixture::when(40 * 60_000).absolute,
        "30 November 2026 at 09:20"
    );
    assert_eq!(
        fixture::when(26 * 60 * 60_000).absolute,
        "29 November 2026 at 08:00"
    );
    assert_eq!(
        fixture::when(30 * 24 * 60 * 60_000).absolute,
        "31 October 2026 at 10:00"
    );
}
