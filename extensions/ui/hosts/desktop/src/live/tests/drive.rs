//! The Drive destination: listed only while the instance admits it, opened
//! only when admitted, its listing settled by generation, a failure drawn
//! failed and then stale over what was held, a document pushed on the
//! working pane to its preview and closed back to the list, its comment authors
//! named, its comment threads answered and resolved, the sync
//! folder chosen and cleared, and the page following the admission.

use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::drive::{CommentThread, DriveFailure};
use systemprompt_models::documents::client::{DriveComment, DriveListing};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::{
    DriveIntent, DriveRead, PreviewBody, PreviewThreads, ThreadAct,
};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{
    self, DriveEffect, DriveEvent, DriveProblem, ID, PreviewRead,
};
use super::super::destinations::drive_threads::ThreadTarget;
use super::super::drive::actions::LEAST_WAIT;
use super::super::drive::ui::{DriveUiEffect, DriveUiEvent};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

const DOCUMENT: &str = "7d1c2b3a-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

fn enabled(ids: &[&str]) -> Event {
    Event::Enabled(Some(ids.iter().map(|id| (*id).to_owned()).collect()))
}

fn listing() -> DriveListing {
    serde_json::from_value(serde_json::json!({
        "folders": [],
        "documents": [{
            "id": DOCUMENT,
            "name": "Plan.md",
            "format": "markdown",
            "mime_type": "text/markdown",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z",
            "size_bytes": 12,
            "my_access": "owner"
        }],
        "next_cursor": null
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn opened() -> (LiveApp, u64) {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let generation = app
        .take_effects()
        .into_iter()
        .find_map(|e| match e {
            Effect::Drive(DriveEffect::Documents { generation, .. }) => Some(generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a listing was asked for"));
    (app, generation)
}

#[test]
fn the_drive_is_listed_only_when_admitted_and_disabled_otherwise() {
    let mut app = signed_in();
    assert!(drive::entry(&app).is_none());
    app.on(enabled(&["brain"]));
    assert!(drive::entry(&app).is_none());
    let row = app.destinations().into_iter().find(|d| d.id == ID);
    assert!(row.is_some_and(|d| d.unavailable.is_some()));
    app.on(enabled(&[ID]));
    assert!(drive::entry(&app).is_some_and(|d| d.unavailable.is_none()));
    assert_eq!(app.destinations().iter().filter(|d| d.id == ID).count(), 1);
}

#[test]
fn a_drive_not_admitted_takes_no_press() {
    let mut app = signed_in();
    app.on(enabled(&["brain"]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(!drive::is_open(&app));
    assert!(app.work.pane.is_empty());
    assert!(
        app.take_effects()
            .iter()
            .all(|e| matches!(e, Effect::WakeToasts(_))),
        "only the toast that says why"
    );
    assert_eq!(app.toasts.queue.shown().len(), 1);
}

#[test]
fn opening_reads_the_folders_and_the_list_and_drops_a_superseded_answer() {
    let (mut app, generation) = opened();
    assert!(drive::is_open(&app));
    assert_eq!(app.drive.page.read, DriveRead::Loading);
    app.on(Event::Drive(DriveEvent::Documents {
        generation: generation.wrapping_add(7),
        result: Ok(listing()),
    }));
    assert_eq!(app.drive.page.read, DriveRead::Loading);
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listing()),
    }));
    assert_eq!(app.drive.page.read, DriveRead::Ready);
    assert_eq!(app.drive.page.entries.len(), 1);
}

#[test]
fn a_failure_is_drawn_and_after_an_answer_the_held_rows_stay() {
    let (mut app, generation) = opened();
    let failed = Err(DriveProblem::Failed(DriveFailure::Failed));
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: failed,
    }));
    assert!(matches!(app.drive.page.read, DriveRead::Failed { .. }));
    drive::intent(&mut app, DriveIntent::RetryLoad);
    let generation = app
        .take_effects()
        .into_iter()
        .find_map(|e| match e {
            Effect::Drive(DriveEffect::Documents { generation, .. }) => Some(generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("Retry reads again"));
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listing()),
    }));
    drive::intent(&mut app, DriveIntent::RetryLoad);
    let generation = app.drive.browse.generation;
    let offline = Err(DriveProblem::Failed(DriveFailure::Unreachable));
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: offline,
    }));
    assert!(matches!(
        app.drive.page.read,
        DriveRead::Offline { saved: Some(_) }
    ));
    assert_eq!(app.drive.page.entries.len(), 1);
}

#[test]
fn a_document_opens_to_its_preview_and_closes() {
    let (mut app, generation) = opened();
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listing()),
    }));
    let row = RowRef(format!("doc:{DOCUMENT}"));
    drive::intent(&mut app, DriveIntent::Open(row.clone()));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(_))))
    );
    assert!(
        app.work.pane.is_empty()
            && super::super::work::centre::document(&app)
                .is_some_and(|open| open.id.as_str() == DOCUMENT),
        "the Drive holds the centre, so its document opens there"
    );
    let preview = app
        .drive
        .page
        .preview
        .clone()
        .unwrap_or_else(|| panic!("a preview is open"));
    assert_eq!(preview.body, PreviewBody::Loading);
    assert_eq!(app.drive.page.selected, Some(row));
    drive::intent(&mut app, DriveIntent::ClosePreview);
    assert!(app.drive.page.preview.is_none());
    assert!(
        app.work.pane.is_empty(),
        "the list is the centre's, and closing the document returns to it"
    );
    assert!(drive::is_open(&app));
}

const COMMENT: &str = "3a4b5c6d-7e8f-4a9b-8c0d-1e2f3a4b5c6d";

fn comment() -> DriveComment {
    serde_json::from_value(serde_json::json!({
        "id": COMMENT,
        "author_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
        "body": "Is the date right?",
        "created_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn previewed() -> LiveApp {
    previewed_with(comment())
}

fn previewed_with(root: DriveComment) -> LiveApp {
    let (mut app, generation) = opened();
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listing()),
    }));
    drive::intent(
        &mut app,
        DriveIntent::Open(RowRef(format!("doc:{DOCUMENT}"))),
    );
    app.take_effects();
    let id = app
        .drive
        .open
        .as_ref()
        .map_or_else(|| panic!("a document is open"), |o| o.id.clone());
    let read = PreviewRead {
        detail: Err(DriveProblem::Withheld),
        text: Err(DriveProblem::Withheld),
        revisions: Err(DriveProblem::Withheld),
        threads: Ok(vec![CommentThread {
            root,
            replies: Vec::new(),
        }]),
    };
    app.on(Event::Drive(DriveEvent::Preview {
        id,
        read: Box::new(read),
    }));
    app
}

fn thread_act(app: &LiveApp, resolve: bool) -> ThreadAct {
    let Some(PreviewThreads::Ready(threads)) =
        app.drive.page.preview.as_ref().map(|p| p.threads.clone())
    else {
        panic!("the threads are read");
    };
    threads
        .first()
        .map(|t| {
            if resolve {
                t.resolve.clone()
            } else {
                t.reply.clone()
            }
        })
        .unwrap_or_default()
}

fn first_author(app: &LiveApp) -> String {
    let Some(PreviewThreads::Ready(threads)) =
        app.drive.page.preview.as_ref().map(|p| p.threads.clone())
    else {
        panic!("the threads are read");
    };
    threads
        .first()
        .and_then(|t| t.comments.first())
        .map_or_else(|| panic!("a comment is drawn"), |c| c.author.clone())
}

#[test]
fn a_comment_names_its_author_and_an_unnamed_one_shows_the_id() {
    assert_eq!(
        first_author(&previewed()),
        "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a"
    );
    let named = DriveComment {
        author_name: Some("Dana Reyes".to_owned()),
        ..comment()
    };
    assert_eq!(first_author(&previewed_with(named)), "Dana Reyes");
}

#[test]
fn a_thread_resolves_in_flight_then_refused_then_landed() {
    let mut app = previewed();
    let row = RowRef(COMMENT.to_owned());
    drive::intent(&mut app, DriveIntent::ResolveThread(row.clone()));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Drive(DriveEffect::ResolveThread(_))]
    ));
    assert_eq!(thread_act(&app, true), ThreadAct::Sending);
    drive::intent(&mut app, DriveIntent::ResolveThread(row.clone()));
    assert!(app.take_effects().is_empty());
    let target = |app: &LiveApp| {
        let id = app
            .drive
            .open
            .as_ref()
            .map_or_else(|| panic!("a document is open"), |o| o.id.clone());
        let thread = comment().id;
        ThreadTarget {
            document: id,
            thread,
        }
    };
    let refused = Err(DriveProblem::Failed(DriveFailure::Forbidden));
    app.on(Event::Drive(DriveEvent::Resolved {
        target: target(&app),
        result: refused,
    }));
    assert!(matches!(thread_act(&app, true), ThreadAct::Refused { .. }));
    drive::intent(&mut app, DriveIntent::ResolveThread(row));
    app.take_effects();
    app.on(Event::Drive(DriveEvent::Resolved {
        target: target(&app),
        result: Ok(()),
    }));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Drive(DriveEffect::Preview(_))]
    ));
    assert_eq!(thread_act(&app, true), ThreadAct::Idle);
}

#[test]
fn a_reply_goes_out_only_with_words_and_clears_when_it_lands() {
    let mut app = previewed();
    drive::intent(&mut app, DriveIntent::ReplyTo(RowRef(COMMENT.to_owned())));
    assert!(app.drive.page.preview.as_ref().is_some_and(
        |p| matches!(&p.threads, PreviewThreads::Ready(t) if t.iter().all(|t| t.replying))
    ));
    drive::intent(&mut app, DriveIntent::SendReply);
    assert!(app.take_effects().is_empty());
    app.drive.threads.reply = TextEdit::new("Yes, it is.");
    drive::intent(&mut app, DriveIntent::SendReply);
    let sent = app.take_effects();
    assert!(
        matches!(&sent[..], [Effect::Drive(DriveEffect::Reply { body, .. })] if body == "Yes, it is.")
    );
    assert_eq!(thread_act(&app, false), ThreadAct::Sending);
    let Some(Effect::Drive(DriveEffect::Reply { target, .. })) = sent.into_iter().next() else {
        panic!("a reply went out");
    };
    app.on(Event::Drive(DriveEvent::Replied {
        target,
        result: Ok(()),
    }));
    assert!(app.drive.threads.replying.is_none());
    assert_eq!(app.drive.threads.reply.text, "");
}

#[test]
fn the_sync_folder_is_chosen_in_the_dialog_and_saved_only_then() {
    let (mut app, _) = opened();
    drive::intent(&mut app, DriveIntent::ChooseSyncFolder);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::ChooseDriveFolder]
    ));
    assert!(app.drive.page.folder.choosing);
    app.on(Event::Drive(DriveEvent::FolderChosen(Ok(None))));
    assert!(app.take_effects().is_empty());
    assert!(!app.drive.page.folder.choosing);
    drive::intent(&mut app, DriveIntent::ChooseSyncFolder);
    app.take_effects();
    app.on(Event::Drive(DriveEvent::FolderChosen(Ok(Some(
        "/home/dana/Drive".into(),
    )))));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Drive(DriveEffect::SetFolder(Some(_)))]
    ));
    app.on(Event::Drive(DriveEvent::FolderSet(Err(
        DriveProblem::Unsaved,
    ))));
    assert!(app.drive.page.folder.problem.is_some());
    drive::intent(&mut app, DriveIntent::StopSync);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Drive(DriveEffect::SetFolder(None))]
    ));
    app.on(Event::Drive(DriveEvent::FolderSet(Ok(()))));
    assert!(!app.drive.page.folder.choosing && app.drive.page.folder.problem.is_none());
}

#[test]
fn an_open_drive_follows_the_admission() {
    let (mut app, _) = opened();
    app.on(enabled(&["brain"]));
    assert!(matches!(
        app.drive.page.admission,
        DestinationAdmission::NotAdmitted(_)
    ));
    app.take_effects();
    app.on(enabled(&[ID]));
    assert_eq!(app.drive.page.admission, DestinationAdmission::Admitted);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Folders)))
    );
}

#[test]
fn the_drive_watch_waits_while_a_read_is_under_way() {
    let (mut app, _) = opened();
    assert!(app.drive.actions.watch.reading);
    for _ in 0..3 {
        let round = app.drive.ui.watch_round;
        app.on(Event::DriveUi(DriveUiEvent::WatchDue(round)));
        let armed = app.take_effects().into_iter().find_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::Watch { after, .. }) => Some(after),
            _ => None,
        });
        assert!(armed.is_some_and(|after| after >= LEAST_WAIT));
    }
}
