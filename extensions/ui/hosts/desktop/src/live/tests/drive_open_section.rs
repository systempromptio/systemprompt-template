//! The open document on the Drive section: a text document opened through
//! it shows its body, comments and revisions; a reply and a settle go
//! through it and a refusal puts each back; a workbook and a deck open
//! inside the same workspace bar; the palette offers the document's own
//! commands only while it is in front; the save state is drawn once.

use systemprompt_harness::client::screen::drive::PreviewText;
use systemprompt_models::documents::client::{DriveComment, DriveRevision};
use systemprompt_ui_sections::drive::NoticeTitle;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::drive::workspace::{DocBody, WorkspaceIntent};
use systemprompt_ui_views::frame::FrameOffers;
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{DriveEffect, DriveEvent, DriveProblem, PreviewRead};
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{workspace_document, workspace_intent};
use super::super::{Effect, Event, LiveApp, Page, palette, view, work};
use super::drive_desks::{DECK_MIME, SHEET_MIME, Server, doc_id, opened, pump, settle};
use super::drive_join::{DOC, browsing, open_document};

const COMMENT: &str = "9f3e4d5c-6071-4c8d-8e9f-1a2b3c4d5e6f";
const WINDOW: (f32, f32) = (1400.0, 900.0);

fn comment(body: &str) -> DriveComment {
    serde_json::from_value(serde_json::json!({
        "id": COMMENT,
        "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
        "author_name": "Ada", "body": body, "parent_id": null,
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn revision() -> DriveRevision {
    serde_json::from_value(serde_json::json!({
        "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f", "document_id": DOC,
        "content_sha256": "00", "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
        "actor_kind": "user", "origin_kind": "upload", "message": "First draft",
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn effects(app: &mut LiveApp) -> Vec<Effect> {
    app.take_effects()
}

// Why: a markdown document opened, its preview read and comments answered.
fn read_open() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    app.on(Event::Drive(DriveEvent::Preview {
        id: doc_id(),
        read: Box::new(PreviewRead {
            detail: Err(DriveProblem::Withheld),
            text: Ok(PreviewText {
                markdown: "# Plan\n\nShip it".to_owned(),
                anchors: Vec::new(),
                truncated: false,
            }),
            revisions: Ok(vec![revision()]),
            threads: Ok(Vec::new()),
        }),
    }));
    app.on(Event::DriveAction(DriveAnswer::Comments {
        id: doc_id(),
        result: Ok(vec![comment("Is this right?")]),
    }));
    effects(&mut app);
    app
}

#[test]
fn a_text_document_opened_through_the_section_shows_its_body_comments_and_revisions() {
    let mut app = browsing("markdown", "text/markdown");
    let subject = WorkSubject::Document {
        id: DOC.to_owned(),
        title: "Plan.md".to_owned(),
    };
    work::work(&mut app, WorkIntent::Open(subject));
    let asked = effects(&mut app);
    assert!(
        asked
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(_)))),
        "the body is read: {asked:?}"
    );
    assert!(app.drive.section.reader.is_some());
    let app = read_open();
    let doc = workspace_document(&app, &doc_id(), "Plan.md");
    assert!(
        matches!(&doc.body, DocBody::Markdown(paras) if paras.len() == 2),
        "{:?}",
        doc.body
    );
    assert_eq!(doc.threads.list().len(), 1);
    assert_eq!(doc.revisions.len(), 1);
    assert_eq!(doc.revisions[0].label, "First draft");
}

#[test]
fn a_reply_and_a_settle_go_through_the_section_and_a_refusal_puts_them_back() {
    let mut app = read_open();
    let row = RowRef(COMMENT.to_owned());
    workspace_intent(&mut app, WorkspaceIntent::ReplyTo(row.clone()));
    app.drive.ui.workspace.reply.edit.text = "Yes".to_owned();
    workspace_intent(&mut app, WorkspaceIntent::SendReply);
    let sent = effects(&mut app);
    assert!(sent.iter().any(
        |e| matches!(e, Effect::DriveAction(DriveRequest::Reply { body, .. }) if body == "Yes")
    ));
    app.on(Event::DriveAction(DriveAnswer::Replied {
        id: doc_id(),
        result: Err(DriveProblem::Withheld),
    }));
    let reader = app.drive.section.reader.clone().unwrap_or_default();
    assert_eq!(reader.replying, Some(row.clone()));
    assert_eq!(app.drive.ui.workspace.reply.edit.text, "Yes");
    assert_eq!(
        app.drive.section.notice.map(|n| n.title),
        Some(NoticeTitle::NotCommented)
    );
    workspace_intent(&mut app, WorkspaceIntent::Resolve(row));
    let ticket = effects(&mut app).into_iter().find_map(|e| match e {
        Effect::DriveAction(DriveRequest::Resolve { ticket, .. }) => Some(ticket),
        _ => None,
    });
    let ticket = ticket.unwrap_or_else(|| panic!("the settle reaches the client"));
    let resolved = |app: &LiveApp| {
        app.drive
            .section
            .reader
            .as_ref()
            .and_then(|r| r.comments.as_ref())
            .and_then(|all| all.first().map(|c| c.resolved))
    };
    assert_eq!(resolved(&app), Some(true));
    app.on(Event::DriveAction(DriveAnswer::Resolved {
        ticket,
        id: doc_id(),
        comment: systemprompt_identifiers::DocumentCommentId::new(COMMENT),
        result: Err(DriveProblem::Withheld),
    }));
    assert_eq!(resolved(&app), Some(false));
}

fn drawn(app: LiveApp) -> Runtime<LiveApp> {
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt
}

fn keys(rt: &Runtime<LiveApp>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key.clone())
        .collect()
}

fn centred(mut app: LiveApp) -> LiveApp {
    app.page = Page::Section(DestinationView::Drive);
    app
}

#[test]
fn a_sheet_and_a_deck_open_inside_the_workspace() {
    for (format, mime, mut server, body) in [
        ("xlsx", SHEET_MIME, Server::sheet(), "sheet-grid"),
        ("pptx", DECK_MIME, Server::deck(), "slides-desk"),
    ] {
        let app = centred(opened(format, mime, &mut server));
        let drawn = keys(&drawn(app));
        for key in [
            "workspace-bar",
            "workspace-back",
            "workspace-title",
            "workspace-share",
            "workspace-desk",
            body,
        ] {
            assert!(drawn.iter().any(|k| k == key), "{format}: {key} not drawn");
        }
    }
}

fn labels(app: &LiveApp) -> Vec<String> {
    palette::entries(app, FrameOffers::ALL, &app.destinations())
        .into_iter()
        .map(|e| e.label)
        .collect()
}

#[test]
fn the_palette_offers_the_document_s_commands_only_while_it_is_in_front() {
    let browsing_only = browsing("markdown", "text/markdown");
    let none = labels(&browsing_only);
    for word in ["Go back to the Drive", "Share this document", "Add a sheet"] {
        assert!(
            !none.iter().any(|l| l == word),
            "{word} listed with no document"
        );
    }
    let text = read_open();
    let listed = labels(&text);
    for word in ["Go back to the Drive", "Share this document"] {
        assert!(listed.iter().any(|l| l == word), "{word} not listed");
    }
    assert!(!listed.iter().any(|l| l == "Add a sheet"));
    let sheet = centred(opened("xlsx", SHEET_MIME, &mut Server::sheet()));
    let listed = labels(&sheet);
    for word in [
        "Go back to the Drive",
        "Share this document",
        "Rename the sheet",
        "Add a sheet",
    ] {
        assert!(
            listed.iter().any(|l| l == word),
            "{word} not listed for a sheet"
        );
    }
}

#[test]
fn the_palette_runs_back_and_add_a_sheet() {
    let mut server = Server::sheet();
    let mut app = centred(opened("xlsx", SHEET_MIME, &mut server));
    let id = |app: &LiveApp, word: &str| {
        palette::entries(app, FrameOffers::ALL, &app.destinations())
            .into_iter()
            .find(|e| e.label == word)
            .map(|e| e.id)
            .unwrap_or_else(|| panic!("{word} is listed"))
    };
    let sheets = |app: &LiveApp| {
        app.drive
            .ui
            .desks
            .sheet
            .as_ref()
            .map_or(0, |d| d.state().pages().len())
    };
    let before = sheets(&app);
    let add = id(&app, "Add a sheet");
    palette::run(&mut app, &add);
    settle(&mut app);
    pump(&mut app, &mut server, &mut []);
    assert_eq!(sheets(&app), before + 1);
    let back = id(&app, "Go back to the Drive");
    palette::run(&mut app, &back);
    assert!(app.drive.open.is_none());
    assert!(app.drive.section.reader.is_none());
}

#[test]
fn the_save_state_is_drawn_once() {
    let mut server = Server::text();
    let app = centred(opened("markdown", "text/markdown", &mut server));
    assert!(
        app.drive.ui.edit.live.is_some(),
        "the text document is joined"
    );
    let drawn = keys(&drawn(app));
    let chips = drawn
        .iter()
        .filter(|k| k.as_str() == "editor-save" || k.as_str() == "workspace-save")
        .count();
    assert_eq!(chips, 1, "the bar states where the edits stand once");
    assert!(
        !drawn.iter().any(|k| k == "collab-notice"),
        "the page repeats the save state"
    );
}
