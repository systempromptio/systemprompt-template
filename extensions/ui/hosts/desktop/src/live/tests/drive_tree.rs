//! The Drive's folder tree read a level at a time: a folder opened reads
//! its subfolders and documents, so a folder, its subfolder and the
//! subfolder's document nest by depth, open and shut, and a reload reads
//! every open folder again and keeps them open.

use systemprompt_drive::view::DocumentItem;
use systemprompt_models::documents::client::{DriveFolder, DriveListing};
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{self, DriveEffect, DriveEvent, ID};
use super::super::destinations::drive_levels::LevelRead;
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

const PLANS: &str = "1a2b3c4d-0000-4000-8000-000000000001";
const ARCHIVE: &str = "1a2b3c4d-0000-4000-8000-000000000002";
const RETRO: &str = "1a2b3c4d-0000-4000-8000-000000000003";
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

fn retrospective() -> DocumentItem {
    let listing: DriveListing = serde_json::from_value(serde_json::json!({
        "folders": [],
        "documents": [{
            "id": RETRO,
            "folder_id": ARCHIVE,
            "name": "Retrospective.md",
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
        .map(DocumentItem::from)
        .unwrap_or_else(|| panic!("a document"))
}

fn row(id: &str) -> RowRef {
    RowRef(format!("folder:{id}"))
}

fn rows(app: &LiveApp) -> Vec<(String, u32, bool)> {
    app.drive
        .page
        .entries
        .iter()
        .map(|e| (e.name.clone(), e.depth, e.expanded))
        .collect()
}

fn levels_asked(effects: &[Effect]) -> Vec<String> {
    let mut asked: Vec<String> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::Drive(DriveEffect::Level(id)) => Some(id.to_string()),
            _ => None,
        })
        .collect();
    asked.sort();
    asked
}

fn answer(app: &mut LiveApp, id: &str, folders: Vec<DriveFolder>, documents: Vec<DocumentItem>) {
    let target = folder(id, None, "any").id;
    app.on(Event::Drive(DriveEvent::Level {
        folder: target,
        read: Box::new(LevelRead {
            folders: Ok(folders),
            documents: Ok(documents),
        }),
    }));
}

// Why: the Drive opened with "Plans" at its root, "Plans" opened to show
// "Archive", and "Archive" opened to show its document.
fn three_levels() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(
        [ID].iter().map(|id| (*id).to_owned()).collect(),
    )));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    app.on(Event::Drive(DriveEvent::Folders(Ok(vec![folder(
        PLANS, None, "Plans",
    )]))));
    drive::intent(&mut app, DriveIntent::Open(row(PLANS)));
    assert_eq!(levels_asked(&app.take_effects()), vec![PLANS.to_owned()]);
    answer(
        &mut app,
        PLANS,
        vec![folder(ARCHIVE, Some(PLANS), "Archive")],
        Vec::new(),
    );
    drive::intent(&mut app, DriveIntent::Open(row(ARCHIVE)));
    assert_eq!(levels_asked(&app.take_effects()), vec![ARCHIVE.to_owned()]);
    answer(&mut app, ARCHIVE, Vec::new(), vec![retrospective()]);
    app
}

#[test]
fn a_folder_its_subfolder_and_its_document_nest_by_depth() {
    let app = three_levels();
    assert_eq!(
        rows(&app),
        vec![
            ("Plans".to_owned(), 0, true),
            ("Archive".to_owned(), 1, true),
            ("Retrospective.md".to_owned(), 2, false),
        ]
    );
}

#[test]
fn a_subfolder_shuts_and_opens_again_with_its_document() {
    let mut app = three_levels();
    drive::intent(&mut app, DriveIntent::ToggleFolder(row(ARCHIVE)));
    assert_eq!(
        rows(&app),
        vec![
            ("Plans".to_owned(), 0, true),
            ("Archive".to_owned(), 1, false)
        ]
    );
    assert!(app.drive.page.entries.iter().all(|e| e.has_children));
    drive::intent(&mut app, DriveIntent::ToggleFolder(row(PLANS)));
    assert_eq!(rows(&app), vec![("Plans".to_owned(), 0, false)]);
    drive::intent(&mut app, DriveIntent::ToggleFolder(row(PLANS)));
    drive::intent(&mut app, DriveIntent::ToggleFolder(row(ARCHIVE)));
    assert_eq!(
        rows(&app),
        vec![
            ("Plans".to_owned(), 0, true),
            ("Archive".to_owned(), 1, true),
            ("Retrospective.md".to_owned(), 2, false),
        ]
    );
}

#[test]
fn a_reload_reads_every_open_folder_and_keeps_them_open() {
    let mut app = three_levels();
    let before = rows(&app);
    drive::read(&mut app);
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Folders)))
    );
    assert_eq!(
        levels_asked(&effects),
        vec![PLANS.to_owned(), ARCHIVE.to_owned()]
    );
    app.on(Event::Drive(DriveEvent::Folders(Ok(vec![folder(
        PLANS, None, "Plans",
    )]))));
    assert_eq!(rows(&app), before);
    answer(
        &mut app,
        PLANS,
        vec![folder(ARCHIVE, Some(PLANS), "Archive")],
        Vec::new(),
    );
    answer(&mut app, ARCHIVE, Vec::new(), vec![retrospective()]);
    assert_eq!(rows(&app), before);
}
