//! The browser drawn from the Drive section and every press carried through
//! it: New document, New sheet and New deck each make their document and
//! open it; the page's state comes from the list's own read, so an old
//! refusal never locks an empty scope; Select all takes only the rows
//! shown; files dropped over a folder upload into it with their progress
//! listed; and a Drive read before the instance was applied is read again
//! at the sync that applies it.

use std::path::PathBuf;

use chrono::Utc;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{SyncCounts, SyncStatus};
use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_models::documents::client::{DriveCreated, DriveListing};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{BrowserIntent, UploadState};

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::port::files_dropped;
use super::super::drive::ui::{browser_intent, browser_page};
use super::super::{Effect, Event, LiveApp};
use super::drive_browse::{requests, row, with_folder};
use super::drive_browse_verbs::relisted;
use super::drive_join::{DOC, answered, browsing, listing};

const ACME: &str = "5e6f7a8b-0000-4000-8000-0000000000a1";
const SHEET: &str = "8e2d3c4b-5f60-4b7c-9d8e-0f1a2b3c4d5e";
const REFUSED: DriveProblem = DriveProblem::Failed(DriveFailure::Forbidden);

fn made(id: &str, name: &str, format: &str) -> DriveCreated {
    serde_json::from_value(serde_json::json!({
        "document": {
            "id": id, "name": name, "format": format, "mime_type": "application/octet-stream",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z"
        },
        "revision": {
            "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "document_id": id,
            "content_sha256": "00", "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "actor_kind": "user", "origin_kind": "create", "created_at": "2026-01-01T00:00:00Z"
        }
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn empty() -> DriveListing {
    serde_json::from_value(serde_json::json!({ "documents": [] })).unwrap_or_else(|e| panic!("{e}"))
}

fn two() -> DriveListing {
    let mut listed = listing("markdown", "text/markdown");
    let mut sheet = serde_json::to_value(&listed.documents[0]).unwrap_or_else(|e| panic!("{e}"));
    sheet["id"] = SHEET.into();
    sheet["name"] = "Budget.xlsx".into();
    sheet["format"] = "xlsx".into();
    listed
        .documents
        .push(serde_json::from_value(sheet).unwrap_or_else(|e| panic!("{e}")));
    listed
}

fn picked(app: &LiveApp) -> Vec<String> {
    let mut ids: Vec<String> = browser_page(app, 1.0)
        .selected
        .into_iter()
        .map(|r| r.0)
        .collect();
    ids.sort();
    ids
}

#[test]
fn new_document_sheet_and_deck_each_make_their_document_and_open_it() {
    let mut app = browsing("markdown", "text/markdown");
    requests(&mut app);
    for (press, name, template, id) in [
        (
            BrowserIntent::NewDocument,
            "Untitled document",
            "blank-markdown",
            "aa000000-0000-4000-8000-000000000001",
        ),
        (
            BrowserIntent::NewSheet,
            "Untitled sheet",
            "blank-xlsx",
            "aa000000-0000-4000-8000-000000000002",
        ),
        (
            BrowserIntent::NewSlides,
            "Untitled presentation",
            "blank-pptx",
            "aa000000-0000-4000-8000-000000000003",
        ),
    ] {
        browser_intent(&mut app, BrowserIntent::ToggleNewMenu);
        assert!(browser_page(&app, 1.0).open.new);
        browser_intent(&mut app, press);
        assert!(!browser_page(&app, 1.0).open.new);
        let asked = requests(&mut app);
        assert!(
            asked.iter().any(|r| matches!(
                r,
                DriveRequest::CreateDocument { name: n, template: t, folder: None }
                    if n == name && t == template
            )),
            "{asked:?}"
        );
        app.on(Event::DriveAction(DriveAnswer::DocumentCreated {
            result: Ok(Box::new(made(id, name, "markdown"))),
        }));
        let opened = requests(&mut app);
        assert!(
            opened
                .iter()
                .any(|r| matches!(r, DriveRequest::Open(doc) if doc.as_str() == id)),
            "{name} opens once made: {opened:?}"
        );
    }
}

#[test]
fn an_old_refusal_never_locks_an_empty_scope() {
    let mut app = browsing("markdown", "text/markdown");
    requests(&mut app);
    browser_intent(&mut app, BrowserIntent::Rename(row(DOC)));
    app.drive.section.naming.text = "Roadmap.md".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    let Some(DriveRequest::Rename { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a rename was asked for");
    };
    app.on(Event::DriveAction(DriveAnswer::Renamed {
        ticket,
        id,
        result: Err(REFUSED),
    }));
    assert!(!app.drive.actions.faults.is_empty(), "a refusal is held");

    browser_intent(&mut app, BrowserIntent::ShowShared);
    assert_eq!(browser_page(&app, 1.0).read, DriveRead::Loading);
    answered(&mut app, empty(), Vec::new());
    let page = browser_page(&app, 1.0);
    assert_eq!(page.read, DriveRead::Ready, "an empty scope reads as empty");
    assert_eq!(page.items.len(), 0);

    browser_intent(&mut app, BrowserIntent::Retry);
    let generation = app.drive.actions.generation;
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation,
        result: Err(REFUSED),
    }));
    assert!(matches!(
        browser_page(&app, 1.0).read,
        DriveRead::Denied { .. }
    ));

    browser_intent(&mut app, BrowserIntent::ShowRecent);
    assert_eq!(browser_page(&app, 1.0).read, DriveRead::Loading);
    answered(&mut app, empty(), Vec::new());
    assert_eq!(browser_page(&app, 1.0).read, DriveRead::Ready);
}

#[test]
fn select_all_takes_only_the_rows_shown() {
    let mut app = with_folder();
    browser_intent(&mut app, BrowserIntent::Retry);
    answered(
        &mut app,
        two(),
        vec![super::drive_browse::folder(ACME, None, "Acme")],
    );
    assert_eq!(browser_page(&app, 1.0).items.len(), 3);

    browser_intent(&mut app, BrowserIntent::Trash(row(SHEET)));
    browser_intent(&mut app, BrowserIntent::SelectAll);
    assert_eq!(
        picked(&app),
        [ACME, DOC],
        "a row in the trash is never picked"
    );
    assert!(browser_page(&app, 1.0).all_selected());
    browser_intent(&mut app, BrowserIntent::ClearSelection);
    assert_eq!(browser_page(&app, 1.0).selected.len(), 0);

    app.drive.ui.browser.filters.types = Pick::Some(vec!["markdown".to_owned()]);
    browser_intent(&mut app, BrowserIntent::Refilter);
    assert_eq!(browser_page(&app, 1.0).items.len(), 1);
    browser_intent(&mut app, BrowserIntent::SelectAll);
    assert_eq!(picked(&app), [DOC], "a filtered-out row is never picked");
    browser_intent(&mut app, BrowserIntent::ClearFilters);
    browser_intent(&mut app, BrowserIntent::ClearSelection);

    app.drive.section.search.text = "plan".to_owned();
    browser_intent(&mut app, BrowserIntent::Search);
    answered(&mut app, listing("markdown", "text/markdown"), Vec::new());
    browser_intent(&mut app, BrowserIntent::SelectAll);
    assert_eq!(picked(&app), [DOC], "only what the search found");
}

#[test]
fn files_dropped_over_a_folder_upload_into_it_with_their_progress() {
    let mut app = with_folder();
    browser_intent(&mut app, BrowserIntent::Open(row(ACME)));
    answered(&mut app, listing("markdown", "text/markdown"), Vec::new());
    requests(&mut app);
    let paths = [PathBuf::from("/tmp/a.txt"), PathBuf::from("/tmp/b.txt")];
    files_dropped(&mut app, &paths);
    let jobs: Vec<_> = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUpload(job) => Some(job),
            _ => None,
        })
        .collect();
    assert_eq!(jobs.len(), 2);
    assert!(
        jobs.iter()
            .all(|j| j.folder.as_ref().is_some_and(|f| f.as_str() == ACME))
    );
    let page = browser_page(&app, 1.0);
    assert_eq!(page.uploads.len(), 2);
    assert!(
        page.uploads
            .iter()
            .all(|u| matches!(u.state, UploadState::Sending { .. }))
    );
    let keys = super::super::drive::row_keys(&app);
    assert!(keys.contains(&format!("browser-upload-{}", page.uploads[0].id.0)));

    browser_intent(
        &mut app,
        BrowserIntent::CancelUpload(page.uploads[0].id.clone()),
    );
    assert!(jobs[0].cancel.is_cancelled());
    browser_intent(
        &mut app,
        BrowserIntent::DismissUpload(page.uploads[0].id.clone()),
    );
    assert_eq!(browser_page(&app, 1.0).uploads.len(), 1);
    relisted(&mut app, listing("markdown", "text/markdown"));
}

#[test]
fn a_drive_read_before_the_instance_was_applied_is_read_again_at_the_sync() {
    let mut app = browsing("markdown", "text/markdown");
    app.drive.section.failed = Some(systemprompt_ui_sections::drive::DriveProblem::Unreachable);
    app.take_effects();
    app.on(Event::Sync(SyncStatus::Synced {
        account: AccountId::new("acct-1"),
        at: Utc::now(),
        counts: SyncCounts::default(),
    }));
    let asked = app.take_effects();
    assert!(
        asked
            .iter()
            .any(|e| matches!(e, Effect::Drive(_) | Effect::DriveAction(_))),
        "the Drive reads again: {asked:?}"
    );
}
