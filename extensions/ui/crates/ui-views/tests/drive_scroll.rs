// A folder of 5,000 documents opens and scrolls with a bounded number of
// rows mounted.

use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::drive::TREE_KEY;
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_host::{DriveApp, view};
use systemprompt_ui_views::drive::{DriveEntry, DrivePage, DriveRead, EntryKind, EntrySync, When};
use systemprompt_ui_views::transcript::RowRef;

use crate::library_support::{BRAND, REGULAR, find, has, run, settle};

// Why: Rune keeps a few viewports of rows mounted; a 800 pt window of the
// densest rows is under 40, so a few hundred is the ceiling.
const MOUNT_BOUND: usize = 300;

fn mounted(rt: &Runtime<DriveApp>) -> usize {
    rt.elements()
        .iter()
        .filter(|e| {
            e.path
                .split_once("drive-rows/")
                .is_some_and(|(_, rest)| !rest.contains('/'))
        })
        .count()
}

#[test]
fn five_thousand_rows_scroll_with_a_bounded_mount() {
    let mut app = DriveApp::new(BRAND, false, SizeClass::Regular);
    app.page = large(5_000);
    let mut rt = run(app, view, REGULAR, false);
    settle(&mut rt);
    let first = mounted(&rt);
    assert!(first > 0 && first < MOUNT_BOUND, "{first} rows mounted");
    let tree = find(&rt, TREE_KEY).rect;
    for _ in 0..40 {
        rt.wheel(tree[0] + tree[2] / 2.0, tree[1] + tree[3] / 2.0, -2_000.0);
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    let later = mounted(&rt);
    assert!(
        later > 0 && later < MOUNT_BOUND,
        "{later} rows mounted after scrolling"
    );
    assert!(
        !has(&rt, "entry-doc-0"),
        "the first rows unmount once far away"
    );
}

// A folder of `n` documents, for the scroll bound.
pub(crate) fn large(n: usize) -> DrivePage {
    let entries = (0..n)
        .map(|i| DriveEntry {
            id: RowRef(format!("doc-{i}")),
            name: format!("Meeting notes {i:04}.md"),
            kind: EntryKind::Markdown,
            depth: 0,
            has_children: false,
            expanded: false,
            access: None,
            modified: When {
                ago_ms: i as i64 * 60_000,
                absolute: "30 November 2026 at 09:12".to_owned(),
            },
            sync: EntrySync::Synced,
        })
        .collect();
    DrivePage {
        read: DriveRead::Ready,
        entries,
        version: n as u64,
        ..DrivePage::default()
    }
}
