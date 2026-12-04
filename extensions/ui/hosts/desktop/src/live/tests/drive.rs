//! The Drive destination: listed only while the instance admits it, opened
//! only when admitted, its listing settled by generation, a failure drawn
//! failed and then stale over what was held, a document pushed on the
//! centre and closed back to the list, the sync folder chosen and cleared,
//! and the page following the admission.

use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_models::documents::client::DriveListing;
use systemprompt_ui_views::drive::{DriveIntent, DriveRead};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{self, DriveEffect, DriveEvent, DriveProblem, ID};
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
    assert!(
        app.drive.section.reader.is_some(),
        "the section holds it open"
    );
    assert_eq!(app.drive.page.selected, Some(row));
    drive::intent(&mut app, DriveIntent::ClosePreview);
    assert!(app.drive.open.is_none());
    assert!(
        app.work.pane.is_empty(),
        "the list is the centre's, and closing the document returns to it"
    );
    assert!(drive::is_open(&app));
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
