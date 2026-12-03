// The Scheduled list's page shape: the table head starts each column where the
// rows do, every title is one style with its sort mark, a list with no tasks
// is the empty state alone, and the filters are chips that Compact keeps.

use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::list::ROUTINES_TABLE_KEY;
use systemprompt_ui_views::scheduled::model::{ListOrder, RoutineSort, ScheduledLoad};

use crate::scheduled_list_host::{ScheduledApp, list, view};
use crate::views_support::{BRAND, REGULAR, WIDE, assert_state, find, has, read, run, sizes};

const COLUMNS: [(&str, &str); 5] = [
    ("name", "name"),
    ("status", "status"),
    ("next", "next"),
    ("last", "last"),
    ("owner", "owner"),
];

fn drawn(
    size: SizeClass,
    window: (f32, f32),
) -> systemprompt_ui_views::components::theme::rune::Runtime<ScheduledApp> {
    run(ScheduledApp::new(BRAND, false, size), view, window, false)
}

#[test]
fn the_head_starts_each_column_where_the_rows_start() {
    for (size, window) in [(SizeClass::Regular, REGULAR), (SizeClass::Wide, WIDE)] {
        let rt = drawn(size, window);
        for row in ["routine-r1", "routine-r2", "routine-r4"] {
            for (head, part) in COLUMNS {
                let h = find(&rt, &format!("scheduled-col-{head}")).rect;
                let c = find(&rt, &format!("{row}-{part}")).rect;
                assert!((h[0] - c[0]).abs() < 0.5, "{row} {head}: {h:?} vs {c:?}");
                assert!((h[2] - c[2]).abs() < 0.5, "{row} {head} width");
            }
        }
        let head = find(&rt, "scheduled-table-head").rect;
        let first = find(&rt, "routine-r1").rect;
        assert!((head[0] - first[0]).abs() < 0.5 && (head[2] - first[2]).abs() < 0.5);
    }
}

#[test]
fn every_title_is_one_size_and_the_sortable_ones_carry_a_mark() {
    let rt = drawn(SizeClass::Regular, REGULAR);
    let heights: Vec<f32> = COLUMNS
        .iter()
        .map(|(head, _)| find(&rt, &format!("scheduled-col-{head}")).rect[3])
        .collect();
    assert!(
        heights.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5),
        "{heights:?}"
    );
    for (head, _) in COLUMNS {
        assert_eq!(
            find(&rt, &format!("scheduled-col-{head}")).role,
            "columnheader"
        );
    }
    for sortable in ["name", "next", "last"] {
        assert!(has(&rt, &format!("scheduled-col-{sortable}-mark")));
    }
    for plain in ["status", "owner"] {
        assert!(!has(&rt, &format!("scheduled-col-{plain}-mark")));
    }
}

#[test]
fn the_sorted_column_says_which_way_it_runs() {
    let mut app = ScheduledApp::new(BRAND, false, SizeClass::Regular);
    app.list.order = ListOrder {
        by: RoutineSort::NextRun,
        descending: true,
    };
    let rt = run(app, view, REGULAR, false);
    assert_eq!(
        find(&rt, "scheduled-col-next").label.unwrap_or_default(),
        "Next run, sorted descending"
    );
    assert_eq!(
        find(&rt, "scheduled-col-name").label.unwrap_or_default(),
        "Sort by Task"
    );
}

#[test]
fn a_list_with_no_tasks_is_the_empty_state_alone() {
    for (size, window) in sizes() {
        let mut app = ScheduledApp::new(BRAND, false, size);
        app.list = list(ScheduledLoad::Ready);
        app.list.rows.clear();
        let mut rt = run(app, view, window, false);
        assert_state(&rt, size);
        assert!(has(&rt, "scheduled-empty"));
        assert!(has(&rt, "scheduled-empty-new"));
        for gone in [
            "scheduled-table-head",
            ROUTINES_TABLE_KEY,
            "scheduled-find",
            "scheduled-filters",
        ] {
            assert!(!has(&rt, gone), "{gone} at {size:?}");
        }
        let (x, y) = {
            let e = find(&rt, "scheduled-empty-new").rect;
            (e[0] + e[2] / 2.0, e[1] + e[3] / 2.0)
        };
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        let sent = read(&mut rt, |a| a.intents.clone());
        assert_eq!(sent, [ScheduledIntent::NewTask], "{size:?}");
    }
}

#[test]
fn filters_are_chips_and_compact_keeps_them() {
    for (size, window) in sizes() {
        let rt = drawn(size, window);
        assert_state(&rt, size);
        assert_eq!(find(&rt, "scheduled-filter-state").role, "group");
        for value in ["active", "paused", "failing", "running"] {
            assert!(
                has(&rt, &format!("scheduled-filter-state-{value}")),
                "{value}"
            );
        }
        assert!(has(&rt, "scheduled-filter-owner"));
        assert!(has(&rt, "routine-r1"));
        assert_eq!(has(&rt, "scheduled-table-head"), !size.is_compact());
    }
}
