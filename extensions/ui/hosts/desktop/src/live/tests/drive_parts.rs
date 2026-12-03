//! The walk's part list after a reload: every Drive row the page draws, at
//! every depth (a folder, its subfolder, the subfolder's subfolder and the
//! document in it), is named in the keys the window reports, while the
//! reload's reads land and once they all have.

use systemprompt_drive::view::DocumentItem;
use systemprompt_models::documents::client::{DriveFolder, DriveListing};
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{self, DriveEvent, ID};
use super::super::destinations::drive_levels::LevelRead;
use super::super::{Event, LiveApp, drive as driven, intents};
use super::signed_in;

const WALK: &str = "5e6f7a8b-0000-4000-8000-000000000001";
const PLANS: &str = "5e6f7a8b-0000-4000-8000-000000000002";
const ARCHIVE: &str = "5e6f7a8b-0000-4000-8000-000000000003";
const ROADMAP: &str = "5e6f7a8b-0000-4000-8000-000000000004";
const RETRO: &str = "5e6f7a8b-0000-4000-8000-000000000005";
const OWNER: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";

fn folder(id: &str, parent: Option<&str>, name: &str) -> DriveFolder {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "parent_id": parent,
        "name": name,
        "owner_user_id": OWNER,
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn document(id: &str, folder: &str, name: &str) -> DocumentItem {
    let listing: DriveListing = serde_json::from_value(serde_json::json!({
        "folders": [],
        "documents": [{
            "id": id,
            "folder_id": folder,
            "name": name,
            "format": "markdown",
            "mime_type": "text/markdown",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": OWNER,
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z",
            "size_bytes": 12,
            "my_access": "owner"
        }],
        "next_cursor": null
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    listing
        .documents
        .first()
        .map_or_else(|| panic!("a document"), DocumentItem::from)
}

fn answer(app: &mut LiveApp, id: &str, folders: Vec<DriveFolder>, documents: Vec<DocumentItem>) {
    app.on(Event::Drive(DriveEvent::Level {
        folder: folder(id, None, "any").id,
        read: Box::new(LevelRead {
            folders: Ok(folders),
            documents: Ok(documents),
        }),
    }));
}

fn root(app: &mut LiveApp) {
    app.on(Event::Drive(DriveEvent::Folders(Ok(vec![folder(
        WALK,
        None,
        "Harness walk",
    )]))));
}

fn walk_level(app: &mut LiveApp) {
    answer(
        app,
        WALK,
        vec![folder(PLANS, Some(WALK), "Plans")],
        Vec::new(),
    );
}

fn plans_level(app: &mut LiveApp) {
    answer(
        app,
        PLANS,
        vec![folder(ARCHIVE, Some(PLANS), "Archive")],
        vec![document(ROADMAP, PLANS, "Roadmap.md")],
    );
}

fn archive_level(app: &mut LiveApp) {
    answer(
        app,
        ARCHIVE,
        Vec::new(),
        vec![document(RETRO, ARCHIVE, "Retrospective.md")],
    );
}

fn open(app: &mut LiveApp, id: &str) {
    drive::intent(app, DriveIntent::Open(RowRef(format!("folder:{id}"))));
}

// Why: the walk's tree: "Harness walk" at the root, "Plans" in it, and
// "Archive" with its document two levels under it, each opened in turn.
fn walked() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    root(&mut app);
    open(&mut app, WALK);
    walk_level(&mut app);
    open(&mut app, PLANS);
    plans_level(&mut app);
    open(&mut app, ARCHIVE);
    archive_level(&mut app);
    app.take_effects();
    app
}

fn names(app: &LiveApp) -> Vec<(String, u32)> {
    app.drive
        .page
        .entries
        .iter()
        .map(|e| (e.name.clone(), e.depth))
        .collect()
}

// Why: the browser's table is what draws the rows now; each row it draws
// must be among the keys the window reports.
fn unreported(app: &LiveApp) -> Vec<String> {
    let keys = driven::row_keys(app);
    driven::ui::browser_rows(app, chrono::Utc::now())
        .iter()
        .filter(|i| !keys.contains(&format!("browser-items-row-{}", i.id.as_str())))
        .map(|i| i.name.clone())
        .collect()
}

#[test]
fn every_drawn_drive_row_is_reported_at_every_depth_after_a_reload() {
    let mut app = walked();
    let mut want = vec![
        ("Harness walk".to_owned(), 0),
        ("Plans".to_owned(), 1),
        ("Roadmap.md".to_owned(), 2),
        ("Archive".to_owned(), 2),
        ("Retrospective.md".to_owned(), 3),
    ];
    want.sort();
    let mut sorted = names(&app);
    sorted.sort();
    assert_eq!(sorted, want, "the walk's tree is drawn at every depth");
    assert!(unreported(&app).is_empty(), "{:?}", unreported(&app));

    drive::read(&mut app);
    app.take_effects();
    let steps: [fn(&mut LiveApp); 4] = [root, walk_level, plans_level, archive_level];
    for step in steps {
        step(&mut app);
        let mut now = names(&app);
        now.sort();
        assert_eq!(
            now, want,
            "a reload keeps every row drawn while its reads land"
        );
        assert!(
            unreported(&app).is_empty(),
            "every drawn row is reported: {:?} are not",
            unreported(&app)
        );
    }
}
