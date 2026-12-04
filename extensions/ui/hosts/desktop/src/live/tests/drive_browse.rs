//! The Drive's browser as one list to move about in: a folder opened from its
//! row, the path back and the way up by key, a folder made and named in
//! place, the search kept across the watch's reads, and the place, the search
//! and the selection kept while a document is opened and left.

use systemprompt_models::documents::client::DriveFolder;
use systemprompt_ui_sections::drive::DriveSheet;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods};
use systemprompt_ui_views::drive::browser::{BrowserIntent, BrowserScope, Editing};
use systemprompt_ui_views::frame::work::WorkSubject;
use systemprompt_ui_views::transcript::RowRef;

use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{browser_intent, browser_page, page_key};
use super::super::{Effect, Event, LiveApp, work};
use super::drive_join::{DOC, answered, browsing, listing};

const ME: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";
const ACME: &str = "5e6f7a8b-0000-4000-8000-0000000000a1";
const Q1: &str = "5e6f7a8b-0000-4000-8000-0000000000a2";

pub(super) fn folder(id: &str, parent: Option<&str>, name: &str) -> DriveFolder {
    serde_json::from_value(serde_json::json!({
        "id": id, "parent_id": parent, "name": name, "owner_user_id": ME,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn requests(app: &mut LiveApp) -> Vec<DriveRequest> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveAction(request) => Some(request),
            _ => None,
        })
        .collect()
}

// Why: the Drive opened on Mine with one folder beside its document.
pub(super) fn with_folder() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Retry);
    answered(
        &mut app,
        listing("markdown", "text/markdown"),
        vec![folder(ACME, None, "Acme")],
    );
    requests(&mut app);
    app
}

pub(super) fn row(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn crumbs(app: &LiveApp) -> Vec<String> {
    browser_page(app, 1.0)
        .path
        .into_iter()
        .map(|c| c.name)
        .collect()
}

fn alt_up() -> KeyEvent {
    KeyEvent {
        key: Key::Up,
        mods: Mods {
            alt: true,
            ..Mods::default()
        },
    }
}

fn inside(app: &mut LiveApp, folders: Vec<DriveFolder>) {
    answered(app, listing("markdown", "text/markdown"), folders);
}

#[test]
fn folders_open_from_their_row_and_the_path_leads_back_by_crumb_and_by_key() {
    let mut app = with_folder();
    let page = browser_page(&app, 1.0);
    assert_eq!(page.items[0].name, "Acme", "folders lead the documents");
    assert_eq!(page.items[1].name, "Plan.md");

    browser_intent(&mut app, BrowserIntent::Open(row(ACME)));
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(
        r,
        DriveRequest::List { scope, folder: Some(f), .. } if scope.as_str() == "folder" && f.as_str() == ACME
    )));
    assert!(
        asked
            .iter()
            .any(|r| matches!(r, DriveRequest::Subfolders(Some(f)) if f.as_str() == ACME))
    );
    assert_eq!(crumbs(&app), ["Acme"]);

    inside(&mut app, vec![folder(Q1, Some(ACME), "Q1")]);
    browser_intent(&mut app, BrowserIntent::Open(row(Q1)));
    assert_eq!(crumbs(&app), ["Acme", "Q1"]);
    browser_intent(&mut app, BrowserIntent::Open(row(ACME)));
    assert_eq!(crumbs(&app), ["Acme"], "a crumb is a way back");

    inside(&mut app, vec![folder(Q1, Some(ACME), "Q1")]);
    browser_intent(&mut app, BrowserIntent::Open(row(Q1)));
    assert!(page_key(&mut app, &alt_up()), "the key goes up one folder");
    assert_eq!(crumbs(&app), ["Acme"]);
    browser_intent(&mut app, BrowserIntent::Up);
    assert_eq!(browser_page(&app, 1.0).scope, BrowserScope::Mine);
}

#[test]
fn a_new_folder_is_made_where_the_person_is_and_named_in_place() {
    let mut app = browsing("markdown", "text/markdown");
    requests(&mut app);
    browser_intent(&mut app, BrowserIntent::NewFolder);
    let asked = requests(&mut app);
    assert!(
        asked.iter().any(|r| matches!(
            r,
            DriveRequest::CreateFolder { name, parent: None } if name == "Untitled folder"
        )),
        "{asked:?}"
    );
    app.on(Event::DriveAction(DriveAnswer::FolderCreated {
        result: Ok(folder(ACME, None, "Untitled folder")),
    }));
    assert_eq!(browser_page(&app, 1.0).editing, Editing::Rename(row(ACME)));
    assert_eq!(app.drive.section.naming.text, "Untitled folder");
    app.drive.section.naming.text = "Plans".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(
        r,
        DriveRequest::RenameFolder { id, name } if id.as_str() == ACME && name == "Plans"
    )));
    assert!(!matches!(app.drive.section.sheet, DriveSheet::Name(_)));
    assert_eq!(browser_page(&app, 1.0).items[0].name, "Plans");
}

#[test]
fn the_search_is_asked_again_by_every_read_until_it_is_cleared() {
    let mut app = browsing("markdown", "text/markdown");
    requests(&mut app);
    app.drive.section.search.text = "plan".to_owned();
    browser_intent(&mut app, BrowserIntent::Search);
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(
        r,
        DriveRequest::Search { text, .. } if text == "plan"
    )));
    assert!(
        !asked
            .iter()
            .any(|r| matches!(r, DriveRequest::Subfolders(_))),
        "a search lists documents, not folders"
    );
    browser_intent(&mut app, BrowserIntent::Retry);
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::Search { .. }))
    );
    browser_intent(&mut app, BrowserIntent::ClearSearch);
    assert_eq!(app.drive.section.search.text, "");
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::List { .. }))
    );
}

#[test]
fn the_place_search_and_selection_survive_a_document_opened_and_left() {
    let mut app = with_folder();
    browser_intent(&mut app, BrowserIntent::Open(row(ACME)));
    inside(&mut app, Vec::new());
    app.drive.section.search.text = "plan".to_owned();
    browser_intent(&mut app, BrowserIntent::ToggleSelect(row(DOC)));
    requests(&mut app);

    let subject = WorkSubject::Document {
        id: DOC.to_owned(),
        title: "Plan.md".to_owned(),
    };
    work::work(
        &mut app,
        systemprompt_ui_views::frame::work::WorkIntent::Open(subject),
    );
    work::leave_detail(&mut app, |s| matches!(s, WorkSubject::Document { .. }));

    let page = browser_page(&app, 1.0);
    assert!(matches!(page.scope, BrowserScope::Folder { ref name, .. } if name == "Acme"));
    assert_eq!(app.drive.section.search.text, "plan");
    assert_eq!(page.selected, [row(DOC)]);
    assert_eq!(crumbs(&app), ["Acme"]);
}
