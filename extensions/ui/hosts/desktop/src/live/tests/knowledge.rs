//! Knowledge reached in the desktop host: the Brain page draws the
//! Knowledge entry, a tap on it opens the knowledge page in the Brain's place
//! and asks for the Drive's folders, each folder level is read once, the
//! folders holding one document per language become nodes, and a node pressed
//! reads the document for the app's language through the Drive's preview.

use systemprompt_device_members::brain::{BrainFeed, BrainStatus};
use systemprompt_drive::view::DocumentItem;
use systemprompt_models::documents::client::{DriveFolder, DriveListing};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::drive::knowledge::{ENTRY_KEY, KNOWLEDGE_KEY, KnowledgeIntent};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::destinations::brain::{BrainEvent, ID as BRAIN};
use super::super::destinations::brain_knowledge;
use super::super::destinations::drive::{DriveEffect, DriveEvent, ID as DRIVE};
use super::super::destinations::drive_levels::LevelRead;
use super::super::{Effect, Event, LiveApp, intents, view};
use super::signed_in;

const WINDOW: (f32, f32) = (1200.0, 800.0);
const ROOT: &str = "3a2b3c4d-0000-4000-8000-000000000001";
const EN: &str = "3a2b3c4d-0000-4000-8000-0000000000e1";
const ES: &str = "3a2b3c4d-0000-4000-8000-0000000000e2";
const OWNER: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";

fn folder(id: &str, name: &str) -> DriveFolder {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "parent_id": null,
        "name": name,
        "owner_user_id": OWNER,
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn document(id: &str, name: &str) -> DocumentItem {
    let listing: DriveListing = serde_json::from_value(serde_json::json!({
        "folders": [],
        "documents": [{
            "id": id,
            "folder_id": ROOT,
            "name": name,
            "format": "markdown",
            "mime_type": "text/markdown",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": OWNER,
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z",
            "size_bytes": 12,
            "my_access": "view"
        }],
        "next_cursor": null
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    listing
        .documents
        .first()
        .map_or_else(|| panic!("a document"), DocumentItem::from)
}

fn settle(rt: &mut Runtime<LiveApp>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

fn drawn(rt: &Runtime<LiveApp>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn effects(rt: &mut Runtime<LiveApp>) -> Vec<Effect> {
    let mut out = Vec::new();
    rt.update(|app, _| out = app.take_effects());
    out
}

fn brain_open() -> Runtime<LiveApp> {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![
        BRAIN.to_owned(),
        DRIVE.to_owned(),
    ])));
    app.on(Event::Brain(BrainEvent::Feed(BrainFeed {
        status: BrainStatus::Enabled,
        ..BrainFeed::default()
    })));
    intents::frame(&mut app, FrameIntent::OpenDestination(BRAIN.to_owned()));
    app.take_effects();
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    settle(&mut rt);
    rt
}

#[test]
fn the_brain_entry_opens_knowledge_and_reads_the_drive() {
    let mut rt = brain_open();
    assert!(
        drawn(&rt, ENTRY_KEY),
        "the Brain page draws the Knowledge entry"
    );
    Run::tap(&mut rt, ENTRY_KEY);
    settle(&mut rt);
    assert!(drawn(&rt, KNOWLEDGE_KEY), "the host draws knowledge");
    assert!(
        effects(&mut rt)
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Folders)))
    );
    rt.update(|app, _| {
        app.on(Event::Drive(DriveEvent::Folders(Ok(vec![folder(
            ROOT,
            "Knowledge",
        )]))));
    });
    let asked: Vec<String> = effects(&mut rt)
        .into_iter()
        .filter_map(|e| match e {
            Effect::Drive(DriveEffect::Level(id)) => Some(id.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(asked, vec![ROOT.to_owned()], "each level is read once");
    rt.update(|app, _| {
        app.on(Event::Drive(DriveEvent::Level {
            folder: folder(ROOT, "Knowledge").id,
            read: Box::new(LevelRead {
                folders: Ok(Vec::new()),
                documents: Ok(vec![
                    document(EN, "Welcome.en.md"),
                    document(ES, "Welcome.es.md"),
                ]),
            }),
        }));
    });
    settle(&mut rt);
    let node = systemprompt_ui_views::drive::knowledge::node_key(ROOT);
    assert!(drawn(&rt, &node), "the folder is a knowledge node");
    assert!(
        effects(&mut rt)
            .iter()
            .all(|e| !matches!(e, Effect::Drive(DriveEffect::Level(_)))),
        "a level read is not asked again"
    );
    Run::tap(&mut rt, &node);
    settle(&mut rt);
    assert!(
        effects(&mut rt)
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(id)) if id.as_ref() == EN)),
        "the English document is read"
    );
    assert!(drawn(&rt, "knowledge-document"));
    rt.update(|app, _| brain_knowledge::intent(app, KnowledgeIntent::Back));
    settle(&mut rt);
    assert!(!drawn(&rt, KNOWLEDGE_KEY));
}
