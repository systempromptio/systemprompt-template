//! The Drive's new views joined to the window: the browser lists a scope
//! and settles its answers, a rename refused is put back, an upload chosen
//! is sent and cancelled, an opened document reads its detail and comments,
//! comments and replies are sent, a PDF this device cannot draw is offered
//! for download, Present takes full screen and the keep-awake lease, and the
//! tabs follow what is opened, moved and closed.

use std::path::PathBuf;

use systemprompt_models::documents::client::{DriveComment, DriveFolder, DriveListing};
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{BrowserIntent, BrowserScope};
use systemprompt_ui_views::drive::workspace::{DocBody, DocThreads, WorkspaceIntent};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::tabs::TabIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{DriveProblem, ID};
use super::super::drive::actions::{DriveAnswer, DriveRequest, UploadFault, UploadStage};
use super::super::drive::ui::{
    DriveUiEvent, browser_intent, browser_page, tab_intent, tab_moved, workspace_document,
    workspace_intent,
};
use super::super::platform_requests::PlatformEffect;
use super::super::{Effect, Event, LiveApp, intents, work};
use super::signed_in;
use crate::platform::pdf::raster::{PdfCapability, capability};

pub(super) const DOC: &str = "7d1c2b3a-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const OTHER: &str = "8e2d3c4b-5f60-4b7c-9d8e-0f1a2b3c4d5e";
const COMMENT: &str = "9f3e4d5c-6071-4c8d-8e9f-1a2b3c4d5e6f";

pub(super) fn listing(format: &str, mime: &str) -> DriveListing {
    serde_json::from_value(serde_json::json!({
        "documents": [{
            "id": DOC, "name": "Plan.md", "format": format, "mime_type": mime,
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
            "size_bytes": 12, "my_access": "owner"
        }]
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn requests(app: &mut LiveApp) -> Vec<DriveRequest> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveAction(request) => Some(request),
            _ => None,
        })
        .collect()
}

// Why: the read the section asked for, answered by its documents and the
// folders of the place it shows; the section draws them once both land.
pub(super) fn answered(app: &mut LiveApp, listed: DriveListing, folders: Vec<DriveFolder>) {
    let generation = app.drive.actions.generation;
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation,
        result: Ok(listed),
    }));
    let parent = app.drive.actions.showing.clone();
    app.on(Event::DriveAction(DriveAnswer::Subfolders {
        parent,
        result: Ok(folders),
    }));
}

// Why: the Drive opened, its first list asked for and answered.
pub(super) fn browsing(format: &str, mime: &str) -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let asked = requests(&mut app);
    assert!(
        asked.iter().any(|r| matches!(r, DriveRequest::List { .. })),
        "{asked:?}"
    );
    assert_eq!(browser_page(&app, 1.0).read, DriveRead::Loading);
    answered(&mut app, listing(format, mime), Vec::new());
    app
}

pub(super) fn open_document(app: &mut LiveApp, id: &str) -> Vec<DriveRequest> {
    let subject = WorkSubject::Document {
        id: id.to_owned(),
        title: "Plan.md".to_owned(),
    };
    work::work(app, WorkIntent::Open(subject));
    requests(app)
}

#[test]
fn the_browser_lists_its_scope_and_draws_the_answer() {
    let mut app = browsing("markdown", "text/markdown");
    let page = browser_page(&app, 1.0);
    assert_eq!(page.read, DriveRead::Ready);
    assert_eq!(page.items.len(), 1);
    assert!(page.items.iter().all(|i| i.can_edit));
    browser_intent(&mut app, BrowserIntent::ShowShared);
    assert_eq!(browser_page(&app, 1.0).scope, BrowserScope::Shared);
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(
        r,
        DriveRequest::List { scope, .. } if scope.as_str() == "shared"
    )));
}

#[test]
fn a_rename_the_instance_refuses_is_put_back() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Rename(RowRef(DOC.to_owned())));
    app.drive.section.naming.text = "Roadmap.md".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    assert_eq!(browser_page(&app, 1.0).items[0].name, "Roadmap.md");
    let Some(DriveRequest::Rename { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a rename was asked for");
    };
    app.on(Event::DriveAction(DriveAnswer::Renamed {
        ticket,
        id,
        result: Err(DriveProblem::Withheld),
    }));
    assert_eq!(browser_page(&app, 1.0).items[0].name, "Plan.md");
}

#[test]
fn files_chosen_upload_and_a_cancel_stops_them() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Upload);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::DriveUi(_)))
    );
    let path = PathBuf::from("/tmp/notes.txt");
    app.on(Event::DriveUi(DriveUiEvent::FilesChosen(Ok(vec![path]))));
    let jobs: Vec<_> = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUpload(job) => Some(job),
            _ => None,
        })
        .collect();
    assert_eq!(jobs.len(), 1);
    let row = browser_page(&app, 1.0).uploads[0].id.clone();
    browser_intent(&mut app, BrowserIntent::CancelUpload(row));
    assert!(jobs[0].cancel.is_cancelled());
    assert_eq!(
        app.drive.actions.uploads.items[0].stage,
        UploadStage::Failed(UploadFault::Cancelled)
    );
    browser_intent(
        &mut app,
        BrowserIntent::DismissUpload(RowRef(String::new())),
    );
    assert_eq!(browser_page(&app, 1.0).uploads.len(), 0);
}

fn comment(body: &str, parent: Option<&str>) -> DriveComment {
    serde_json::from_value(serde_json::json!({
        "id": if parent.is_some() { OTHER } else { COMMENT },
        "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
        "author_name": "Ada", "body": body, "parent_id": parent,
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn an_opened_document_reads_its_comments_and_sends_a_reply_and_a_comment() {
    let mut app = browsing("markdown", "text/markdown");
    let asked = open_document(&mut app, DOC);
    assert!(asked.iter().any(|r| matches!(r, DriveRequest::Open(_))));
    assert!(asked.iter().any(|r| matches!(r, DriveRequest::Comments(_))));
    let id = app
        .drive
        .open
        .as_ref()
        .map_or_else(|| panic!("open"), |o| o.id.clone());
    let doc = workspace_document(&app, &id, "Plan.md");
    assert_eq!(doc.threads, DocThreads::Loading);
    app.on(Event::DriveAction(DriveAnswer::Comments {
        id: id.clone(),
        result: Ok(vec![
            comment("Why?", None),
            comment("Because.", Some(COMMENT)),
        ]),
    }));
    let doc = workspace_document(&app, &id, "Plan.md");
    assert_eq!(doc.threads.list().len(), 1);
    assert_eq!(doc.threads.list()[0].comments.len(), 2);
    workspace_intent(
        &mut app,
        WorkspaceIntent::ReplyTo(RowRef(COMMENT.to_owned())),
    );
    app.drive.ui.workspace.reply.edit.text = "Agreed".to_owned();
    workspace_intent(&mut app, WorkspaceIntent::SendReply);
    assert!(
        matches!(requests(&mut app).pop(), Some(DriveRequest::Reply { body, .. }) if body == "Agreed")
    );
    workspace_intent(&mut app, WorkspaceIntent::CommentOn(RowRef("0".to_owned())));
    assert!(app.drive.ui.workspace.popup.spot().is_some());
    app.drive.ui.workspace.note.text = "Look here".to_owned();
    workspace_intent(&mut app, WorkspaceIntent::SendComment);
    assert!(
        matches!(requests(&mut app).pop(), Some(DriveRequest::Comment { body, .. }) if body == "Look here")
    );
    app.on(Event::DriveAction(DriveAnswer::Commented {
        id,
        result: Ok(Box::new(comment("Look here", None))),
    }));
    assert_eq!(app.drive.actions.comments.len(), 3);
}

#[test]
fn a_pdf_this_device_cannot_draw_is_offered_for_download() {
    let mut app = browsing("pdf", "application/pdf");
    open_document(&mut app, DOC);
    let id = app
        .drive
        .open
        .as_ref()
        .map_or_else(|| panic!("open"), |o| o.id.clone());
    let body = workspace_document(&app, &id, "Plan.pdf").body;
    match capability() {
        PdfCapability::Missing => assert!(matches!(body, DocBody::Unviewable)),
        PdfCapability::Available => assert!(matches!(body, DocBody::Pdf { .. })),
    }
}

#[test]
fn present_takes_full_screen_and_the_keep_awake_lease_and_gives_them_back() {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    let platform = |app: &mut LiveApp| -> Vec<PlatformEffect> {
        app.take_effects()
            .into_iter()
            .filter_map(|e| match e {
                Effect::Platform(p) => Some(p),
                _ => None,
            })
            .collect()
    };
    workspace_intent(&mut app, WorkspaceIntent::Present);
    let on = platform(&mut app);
    assert!(on.contains(&PlatformEffect::FullScreen(true)), "{on:?}");
    assert!(on.iter().any(|p| matches!(p, PlatformEffect::KeepAwake(_))));
    assert!(app.drive.ui.workspace.presenting);
    workspace_intent(&mut app, WorkspaceIntent::ExitPresent);
    let off = platform(&mut app);
    assert!(off.contains(&PlatformEffect::FullScreen(false)), "{off:?}");
    assert!(!app.drive.ui.workspace.presenting);
}

#[test]
fn tabs_follow_what_is_opened_moved_and_closed() {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    open_document(&mut app, OTHER);
    let order = |app: &LiveApp| -> Vec<String> {
        app.drive
            .ui
            .tabs
            .tabs
            .iter()
            .map(|t| t.id.to_string())
            .collect()
    };
    assert_eq!(order(&app), vec![DOC.to_owned(), OTHER.to_owned()]);
    tab_moved(&mut app, 0, 1);
    assert_eq!(order(&app), vec![OTHER.to_owned(), DOC.to_owned()]);
    tab_intent(&mut app, TabIntent::Close(RowRef(OTHER.to_owned())));
    assert_eq!(order(&app), vec![DOC.to_owned()]);
    assert!(
        app.drive
            .ui
            .tabs
            .selected
            .as_ref()
            .is_some_and(|s| s.as_str() == DOC)
    );
    tab_intent(&mut app, TabIntent::Close(RowRef(DOC.to_owned())));
    assert_eq!(app.drive.ui.tabs.tabs.len(), 0);
}
