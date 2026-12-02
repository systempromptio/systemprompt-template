// The Drive in the 320 pt working pane: folders first, each open folder's
// documents nested under it one level in, a shut folder's not drawn, and
// every row, name and toolbar inside the pane's width.
#![expect(clippy::panic, reason = "a test helper fails by panicking")]

use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Runtime, col};
use systemprompt_ui_views::drive::{drive_page, entry_key};
use systemprompt_ui_views::frame::SizeClass;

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
