// The Drive in the 320 pt working pane: folders first, each open folder's
// documents nested under it one level in, a shut folder's not drawn, and
// every row, name and toolbar inside the pane's width.

use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Runtime, col};
use systemprompt_ui_views::drive::{
    DriveEntry, DrivePage, DriveRead, EntryKind, EntrySync, When, drive_page, entry_key,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::drive_host::{DriveApp, HOST};
use crate::views_support::{BRAND, find, run};

const PANE: f32 = 320.0;

fn pane(app: &DriveApp, _: &mut Cx<DriveApp>) -> El {
    col().key("pane").w_full().h_full().child(drive_page(
        app.tokens(),
        &app.page,
        &app.search,
        HOST,
        app.size,
    ))
}

fn ident(rt: &Runtime<DriveApp>, id: &str) -> ElementInfo {
    let row = find(rt, &entry_key(id));
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("ident") && e.path.starts_with(&row.path) && !e.exiting)
        .unwrap_or_else(|| panic!("{id} draws its name"))
}

#[test]
fn the_tree_nests_documents_under_their_folders_at_the_pane_width() {
    let rt = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        pane,
        (PANE, 720.0),
        false,
    );
    let order = ["contracts", "archive", "msa", "renewal", "design", "notes"];
    let tops: Vec<f32> = order
        .iter()
        .map(|id| find(&rt, &entry_key(id)).rect[1])
        .collect();
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "folders lead and documents follow their folder: {tops:?}"
    );
    assert!(
        rt.elements()
            .iter()
            .all(|e| e.key.as_deref() != Some(entry_key("brand").as_str()) || e.exiting),
        "a shut folder's documents are not drawn"
    );
    let folder = ident(&rt, "contracts").rect[0];
    let inside = ident(&rt, "msa").rect[0];
    let root = ident(&rt, "notes").rect[0];
    assert!(inside > folder + 0.5, "a document sits one level in");
    assert!(
        (root - folder).abs() < 0.5,
        "a root document sits with the root folders"
    );
    for id in order {
        let row = find(&rt, &entry_key(id)).rect;
        assert!(
            row[0] >= -0.5 && row[0] + row[2] <= PANE + 0.5,
            "{id} fits: {row:?}"
        );
        let name = ident(&rt, id).rect;
        assert!(
            name[2] > 0.0 && name[0] + name[2] <= row[0] + row[2] + 0.5,
            "{id}'s name fits"
        );
    }
    let bar = find(&rt, "drive-toolbar").rect;
    assert!(
        bar[0] + bar[2] <= PANE + 0.5,
        "the search and sort fit: {bar:?}"
    );
}

// Why: a person with more documents than the pane holds reaches the last one
// by scrolling, with the sync line still in view under the tree.
#[test]
fn the_last_of_forty_rows_scrolls_into_a_short_pane_above_the_sync_line() {
    let mut app = DriveApp::new(BRAND, false, SizeClass::Regular);
    app.page = large(40);
    let mut rt = run(app, pane, (PANE, 500.0), false);
    crate::views_support::settle(&mut rt);
    let tree = find(&rt, systemprompt_ui_views::drive::TREE_KEY).rect;
    assert!(
        tree[1] + tree[3] <= 500.5,
        "the tree is bounded by the pane: {tree:?}"
    );
    for _ in 0..40 {
        rt.wheel(tree[0] + tree[2] / 2.0, tree[1] + tree[3] / 2.0, -400.0);
        rt.frame(1.0 / 60.0);
    }
    crate::views_support::settle(&mut rt);
    let last = find(&rt, &entry_key("doc-39")).rect;
    assert!(
        last[1] >= tree[1] - 0.5 && last[1] + last[3] <= tree[1] + tree[3] + 0.5,
        "the last row is in the tree's view: {last:?} in {tree:?}"
    );
    let sync = find(&rt, systemprompt_ui_views::drive::SYNC_KEY).rect;
    assert!(
        sync[1] + sync[3] <= 500.5,
        "the sync line stays in view: {sync:?}"
    );
}

// A folder of `n` documents.
fn large(n: usize) -> DrivePage {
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
