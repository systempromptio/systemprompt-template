//! The Drive's actions: a write shown at once and put back when refused, the
//! actions a person's access offers, the watch's cadence and the uploads.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use systemprompt_drive::UploadProgress;
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_models::documents::client::{
    DriveCreated, DriveDetail, DriveDocument, DriveListing, DriveScope,
};
use systemprompt_ui_screens::build::drive::DriveFailure;

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{
    DriveAbilities, DriveAbility, DriveActions, DriveAnswer, DriveRequest, DriveVerb, DriveWatch,
    FOCUS_GAP, IDLE, LEAST_WAIT, PUSHED, UploadFault, UploadStage, WATCHED,
};

const OWNER: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";
const PLANS: &str = "5e6f7a8b-0000-4000-8000-000000000002";
const OTHER: &str = "5e6f7a8b-0000-4000-8000-000000000003";
const A: &str = "6a6f7a8b-0000-4000-8000-000000000001";
const B: &str = "6a6f7a8b-0000-4000-8000-000000000002";
const C: &str = "6a6f7a8b-0000-4000-8000-000000000003";
const REFUSED: DriveProblem = DriveProblem::Failed(DriveFailure::Forbidden);

fn document(id: &str, name: &str, access: &str) -> DriveDocument {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "folder_id": PLANS,
        "name": name,
        "format": "markdown",
        "mime_type": "text/markdown",
        "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
        "owner_user_id": OWNER,
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z",
        "size_bytes": 12,
        "my_access": access
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn item(id: &str, name: &str, access: &str) -> DocumentItem {
    DocumentItem::from(&document(id, name, access))
}

fn id(raw: &str) -> DocumentId {
    DocumentId::new(raw)
}

fn folder(raw: &str) -> DocumentFolderId {
    DocumentFolderId::new(raw)
}

fn listed(access: &str) -> DriveActions {
    let mut actions = DriveActions::default();
    let generation = match actions.list(DriveScope::Folder, Some(folder(PLANS))) {
        DriveRequest::List { generation, .. } => generation,
        other => panic!("a listing, not {other:?}"),
    };
    let listing = DriveListing {
        folders: Vec::new(),
        documents: vec![
            document(A, "Plan", access),
            document(B, "Notes", access),
            document(C, "Retro", access),
        ],
        next_cursor: None,
    };
    actions.on_answer(DriveAnswer::Listed {
        generation,
        result: Ok(listing),
    });
    actions
}

fn names(actions: &DriveActions) -> Vec<&str> {
    actions.items.iter().map(|i| i.name.as_str()).collect()
}

#[test]
fn a_refused_rename_puts_the_name_back_and_names_the_failure() {
    let mut actions = listed("edit");
    let Some(DriveRequest::Rename { ticket, .. }) = actions.rename(&id(A), "Roadmap") else {
        panic!("a rename");
    };
    assert_eq!(names(&actions), ["Roadmap", "Notes", "Retro"]);
    actions.on_answer(DriveAnswer::Renamed {
        ticket,
        id: id(A),
        result: Err(REFUSED),
    });
    assert_eq!(names(&actions), ["Plan", "Notes", "Retro"]);
    assert_eq!(
        actions.faults.last().map(|f| f.verb),
        Some(DriveVerb::Rename)
    );
    assert!(!actions.optimism.pending(&id(A)));
}

#[test]
fn a_refused_trash_puts_the_document_back_where_it_was() {
    let mut actions = listed("own");
    let Some(DriveRequest::Trash { ticket, .. }) = actions.trash(&id(B)) else {
        panic!("a trash");
    };
    assert_eq!(names(&actions), ["Plan", "Retro"]);
    actions.on_answer(DriveAnswer::Trashed {
        ticket,
        id: id(B),
        result: Err(REFUSED),
    });
    assert_eq!(names(&actions), ["Plan", "Notes", "Retro"]);
}

#[test]
fn a_move_out_of_the_folder_leaves_it_and_the_answer_settles_it() {
    let mut actions = listed("edit");
    let Some(DriveRequest::Move { ticket, .. }) = actions.move_to(&id(C), Some(folder(OTHER)))
    else {
        panic!("a move");
    };
    assert_eq!(names(&actions), ["Plan", "Notes"]);
    let moved = document(C, "Retro", "edit");
    actions.on_answer(DriveAnswer::Moved {
        ticket,
        id: id(C),
        result: Ok(Box::new(moved)),
    });
    assert_eq!(names(&actions), ["Plan", "Notes"]);
    assert_eq!(actions.faults, []);
}

#[test]
fn only_the_latest_write_answer_counts() {
    let mut actions = listed("edit");
    let Some(DriveRequest::Rename { ticket: first, .. }) = actions.rename(&id(A), "One") else {
        panic!("a rename");
    };
    let Some(DriveRequest::Rename { ticket: second, .. }) = actions.rename(&id(A), "Two") else {
        panic!("a rename");
    };
    actions.on_answer(DriveAnswer::Renamed {
        ticket: first,
        id: id(A),
        result: Err(REFUSED),
    });
    assert_eq!(names(&actions)[0], "Two");
    actions.on_answer(DriveAnswer::Renamed {
        ticket: second,
        id: id(A),
        result: Err(REFUSED),
    });
    assert_eq!(names(&actions)[0], "Plan");
    assert_ne!(first, second);
}

#[test]
fn the_access_decides_which_actions_exist() {
    let view = DriveAbilities::of(&item(A, "Plan", "view"));
    assert_eq!(view.offered(), [DriveAbility::Open, DriveAbility::Copy]);
    let comment = DriveAbilities::of(&item(A, "Plan", "commenter"));
    assert!(comment.allows(DriveAbility::Reply) && !comment.allows(DriveAbility::Rename));
    let edit = DriveAbilities::of(&item(A, "Plan", "edit"));
    assert!(edit.allows(DriveAbility::Move) && !edit.allows(DriveAbility::Trash));
    let own = DriveAbilities::of(&item(A, "Plan", "owner"));
    assert_eq!(own.offered().len(), DriveAbility::ALL.len());
    let mut viewer = listed("view");
    assert!(viewer.rename(&id(A), "Mine").is_none());
    assert!(viewer.trash(&id(A)).is_none());
    assert_eq!(names(&viewer), ["Plan", "Notes", "Retro"]);
}

#[test]
fn an_answer_to_a_superseded_listing_is_dropped() {
    let mut actions = listed("edit");
    let _ = actions.list(DriveScope::Folder, Some(folder(OTHER)));
    actions.on_answer(DriveAnswer::Listed {
        generation: 1,
        result: Err(REFUSED),
    });
    assert_eq!(actions.faults, []);
    assert_eq!(names(&actions).len(), 3);
}

#[test]
fn the_watch_reads_on_its_cadence_and_backs_off_after_failures() {
    let mut watch = DriveWatch::default();
    assert_eq!(watch.cadence(), IDLE);
    watch.watch();
    assert_eq!(watch.cadence(), WATCHED);
    watch.pushed = true;
    assert_eq!(watch.cadence(), PUSHED);
    watch.pushed = false;
    let start = Instant::now();
    assert!(watch.due(start));
    watch.began();
    assert!(!watch.due(start) && !watch.hinted());
    assert!(watch.answered(false, start));
    assert_eq!(watch.cadence(), WATCHED * 2);
    for _ in 0..10 {
        watch.began();
        let _ = watch.answered(false, start);
    }
    assert_eq!(watch.cadence(), IDLE);
    let _ = watch.answered(true, start);
    assert_eq!(watch.cadence(), WATCHED);
    assert!(!watch.focused(start + Duration::from_secs(1)));
    assert!(watch.focused(start + FOCUS_GAP));
    assert!(watch.due(start + WATCHED));
    watch.unwatch();
    assert!(!watch.due(start + WATCHED));
}

#[test]
fn the_watch_never_arms_a_zero_wait() {
    let mut watch = DriveWatch::default();
    let start = Instant::now();
    assert_eq!(watch.wait(start), LEAST_WAIT);
    watch.watch();
    watch.began();
    assert_eq!(watch.wait(start), WATCHED);
    assert_eq!(watch.wait(start + IDLE * 2), WATCHED);
    let _ = watch.answered(true, start);
    assert_eq!(watch.wait(start + WATCHED * 3), LEAST_WAIT);
    assert_eq!(
        Some(watch.wait(start + Duration::from_secs(5))),
        WATCHED.checked_sub(Duration::from_secs(5))
    );
}

#[test]
fn uploads_show_progress_cancel_and_land_in_the_folder() {
    let mut actions = listed("edit");
    let paths = [PathBuf::from("/tmp/a.md"), PathBuf::from("/tmp/b.md")];
    let jobs = actions.uploads.enqueue(&paths, Some(&folder(PLANS)), None);
    let (first, second) = (jobs[0].ticket, jobs[1].ticket);
    assert_eq!(jobs[0].name, "a.md");
    let progress = UploadProgress {
        sent_bytes: 4,
        total_bytes: 8,
        parts_sent: 1,
        parts_total: 2,
    };
    actions.on_answer(DriveAnswer::UploadProgress {
        ticket: first,
        progress,
    });
    assert_eq!(
        actions.uploads.items[0].stage,
        UploadStage::Sending { sent: 4, total: 8 }
    );
    assert!(actions.uploads.cancel(second));
    assert!(jobs[1].cancel.is_cancelled());
    assert_eq!(
        actions.uploads.items[1].stage,
        UploadStage::Failed(UploadFault::Cancelled)
    );
    let created: DriveCreated = serde_json::from_value(serde_json::json!({
        "document": document("6a6f7a8b-0000-4000-8000-000000000009", "a.md", "own"),
        "revision": {
            "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "document_id": "6a6f7a8b-0000-4000-8000-000000000009",
            "content_sha256": "00",
            "author_user_id": OWNER,
            "actor_kind": "user",
            "origin_kind": "upload",
            "created_at": "2026-01-01T00:00:00Z"
        }
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    actions.on_answer(DriveAnswer::Uploaded {
        ticket: first,
        result: Ok(Box::new(created)),
    });
    assert_eq!(names(&actions)[0], "a.md");
    assert!(matches!(
        actions.uploads.items[0].stage,
        UploadStage::Done(_)
    ));
    let failed = actions.uploads.enqueue(&paths[..1], None, None);
    actions.on_answer(DriveAnswer::Uploaded {
        ticket: failed[0].ticket,
        result: Err(UploadFault::Problem(REFUSED)),
    });
    assert_eq!(
        actions.faults.last().map(|f| f.verb),
        Some(DriveVerb::Upload)
    );
}

#[test]
fn an_open_document_outside_the_listing_keeps_its_stated_access() {
    let mut actions = listed("view");
    let elsewhere = "6a6f7a8b-0000-4000-8000-000000000004";
    assert_eq!(actions.abilities(&id(elsewhere)).level, None);
    let detail: DriveDetail = serde_json::from_value(serde_json::json!({
        "document": document(elsewhere, "Elsewhere", "view"),
        "head": {
            "id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "document_id": elsewhere,
            "content_sha256": "00",
            "author_user_id": OWNER,
            "actor_kind": "user",
            "origin_kind": "upload",
            "created_at": "2026-01-01T00:00:00Z"
        },
        "my_access": "edit"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    actions.on_answer(DriveAnswer::Opened {
        id: id(elsewhere),
        result: Ok(Box::new(detail)),
    });
    assert_eq!(
        actions.abilities(&id(elsewhere)).level,
        Some(AccessLevel::Edit)
    );
    assert_eq!(actions.abilities(&id(A)).level, Some(AccessLevel::View));
}

mod export_and_ask {
    use systemprompt_drive::client::ContentFormat;
    use systemprompt_ui_views::drive::browser::BrowserIntent;
    use systemprompt_ui_views::transcript::RowRef;

    use super::super::super::drive::actions::ExportAs;
    use super::super::super::drive::ui::{DriveUiEffect, browser_intent};
    use super::super::super::{Effect, Page};
    use super::super::drive_join::{DOC, browsing};

    fn exported(effects: Vec<Effect>) -> Option<(String, ContentFormat)> {
        effects.into_iter().find_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::Export { name, format, .. }) => Some((name, format)),
            _ => None,
        })
    }

    #[test]
    fn the_export_keeps_the_name_with_its_own_extension() {
        assert_eq!(ExportAs::Pdf.file_name("Plan.md"), "Plan.pdf");
        assert_eq!(
            ExportAs::Markdown.file_name("Roadmap 2027.docx"),
            "Roadmap 2027.md"
        );
        assert_eq!(ExportAs::Markdown.file_name(".notes"), ".notes.md");
        assert_eq!(ExportAs::Pdf.file_name("Plan"), "Plan.pdf");
    }

    #[test]
    fn export_from_the_menu_reaches_the_download_as_pdf_and_markdown() {
        let mut app = browsing("markdown", "text/markdown");
        app.take_effects();
        browser_intent(&mut app, BrowserIntent::ExportPdf(RowRef(DOC.to_owned())));
        assert_eq!(
            exported(app.take_effects()),
            Some(("Plan.pdf".to_owned(), ContentFormat::Pdf))
        );
        browser_intent(
            &mut app,
            BrowserIntent::ExportMarkdown(RowRef(DOC.to_owned())),
        );
        assert_eq!(
            exported(app.take_effects()),
            Some(("Plan.md".to_owned(), ContentFormat::Markdown))
        );
    }

    #[test]
    fn ask_the_agent_opens_a_chat_with_the_document_in_its_draft() {
        let mut app = browsing("markdown", "text/markdown");
        app.take_effects();
        browser_intent(&mut app, BrowserIntent::AskAgent(RowRef(DOC.to_owned())));
        assert_eq!(app.page, Page::Session);
        assert!(
            app.composer.draft.text.contains("Plan.md"),
            "{}",
            app.composer.draft.text
        );
        assert!(
            app.take_effects()
                .iter()
                .any(|e| matches!(e, Effect::FocusInput))
        );
    }
}
