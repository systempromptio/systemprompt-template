//! The desktop as the Drive section's host: a read the section asks for is
//! answered into the section and a superseded one dropped, New document,
//! New sheet and New deck each reach the client as a create of their kind
//! and come back as the section's row, and a rename the instance refuses
//! puts the section's row back with the reason said.

use systemprompt_models::documents::client::DriveCreated;
use systemprompt_ui_sections::drive::model::{DocKind, DriveScope};
use systemprompt_ui_sections::drive::{DriveIntent, DriveNoticeTitle, dispatch, enter};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::{Effect, Event, LiveApp};
use super::drive_join::{DOC, answered, browsing, listing};

fn requests(app: &mut LiveApp) -> Vec<DriveRequest> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveAction(request) => Some(request),
            _ => None,
        })
        .collect()
}

fn read_generation(asked: &[DriveRequest]) -> u64 {
    asked
        .iter()
        .find_map(|r| match r {
            DriveRequest::List { generation, .. } => Some(*generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a read was asked for: {asked:?}"))
}

fn section_listed(app: &mut LiveApp) {
    enter(app, Locale::En);
    requests(app);
    answered(app, listing("markdown", "text/markdown"), Vec::new());
}

fn names(app: &LiveApp) -> Vec<String> {
    app.drive
        .section
        .shown()
        .into_iter()
        .map(|e| e.name)
        .collect()
}

#[test]
fn a_read_the_section_asks_for_is_answered_into_it_and_a_superseded_one_drops() {
    let mut app = browsing("markdown", "text/markdown");
    enter(&mut app, Locale::En);
    let first = read_generation(&requests(&mut app));
    assert_eq!(first, app.drive.actions.generation);
    dispatch(&mut app, DriveIntent::Show(DriveScope::Shared));
    let second = read_generation(&requests(&mut app));
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation: first,
        result: Ok(listing("markdown", "text/markdown")),
    }));
    assert!(app.drive.section.entries.is_none());
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation: second,
        result: Ok(listing("markdown", "text/markdown")),
    }));
    assert_eq!(names(&app), ["Plan.md"]);
    assert_eq!(app.drive.actions.items.len(), 1);
}

fn created(name: &str) -> DriveCreated {
    serde_json::from_value(serde_json::json!({
        "document": {
            "id": "8e2d3c4b-5f60-4b7c-9d8e-0f1a2b3c4d5e", "name": name, "format": "xlsx",
            "mime_type": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z"
        },
        "revision": {
            "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "document_id": "8e2d3c4b-5f60-4b7c-9d8e-0f1a2b3c4d5e",
            "content_sha256": "00", "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "actor_kind": "user", "origin_kind": "create", "created_at": "2026-01-01T00:00:00Z"
        }
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_document_a_sheet_and_a_deck_are_each_created_from_their_template() {
    let mut app = browsing("markdown", "text/markdown");
    section_listed(&mut app);
    requests(&mut app);
    for (kind, template) in [
        (DocKind::Markdown, "blank-markdown"),
        (DocKind::Sheet, "blank-xlsx"),
        (DocKind::Slides, "blank-pptx"),
    ] {
        dispatch(&mut app, DriveIntent::AskNewDocument(kind));
        app.drive.section.naming.text = "Q3".to_owned();
        dispatch(&mut app, DriveIntent::SubmitName);
        let asked = requests(&mut app);
        assert!(
            asked.iter().any(|r| matches!(
                r,
                DriveRequest::CreateDocument { name, template: t, folder: None }
                    if name == "Q3" && t == template
            )),
            "{asked:?}"
        );
        app.on(Event::DriveAction(DriveAnswer::DocumentCreated {
            result: Ok(Box::new(created("Q3"))),
        }));
        let reread = requests(&mut app);
        assert!(
            reread
                .iter()
                .any(|r| matches!(r, DriveRequest::List { .. })),
            "{reread:?}"
        );
    }
}

#[test]
fn a_rename_the_instance_refuses_puts_the_section_row_back() {
    let mut app = browsing("markdown", "text/markdown");
    section_listed(&mut app);
    requests(&mut app);
    dispatch(&mut app, DriveIntent::AskRename(RowRef(DOC.to_owned())));
    app.drive.section.naming.text = "Roadmap.md".to_owned();
    dispatch(&mut app, DriveIntent::SubmitName);
    assert_eq!(names(&app), ["Roadmap.md"]);
    let Some(DriveRequest::Rename { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a rename was asked for");
    };
    app.on(Event::DriveAction(DriveAnswer::Renamed {
        ticket,
        id,
        result: Err(DriveProblem::Withheld),
    }));
    assert_eq!(names(&app), ["Plan.md"]);
    assert_eq!(
        app.drive.section.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Changed)
    );
}
