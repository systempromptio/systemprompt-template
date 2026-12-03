//! The browser for a person with nothing of their own yet (a first folder is
//! theirs to name), what a press of Trash does with a folder in it, and a
//! scope that has no rows loading and being refused on its own.

use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{BrowserIntent, BrowserNotice, NoticeVerb, Owner};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{browser_intent, browser_page};
use super::super::{Event, LiveApp};
use super::drive_browse::{folder, requests};
use super::drive_join::{DOC, browsing};

const ACME: &str = "5e6f7a8b-0000-4000-8000-0000000000a1";

fn folder_row() -> RowRef {
    RowRef(format!("folder:{ACME}"))
}

fn newcomer() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    app.drive.actions.me = None;
    app.drive.actions.items.clear();
    requests(&mut app);
    app
}

#[test]
fn a_first_folder_is_its_makers_to_name_and_move() {
    let mut app = newcomer();
    browser_intent(&mut app, BrowserIntent::NewFolder);
    app.on(Event::DriveAction(DriveAnswer::FolderCreated {
        result: Ok(folder(ACME, None, "Untitled folder")),
    }));
    requests(&mut app);
    app.drive.ui.browser.rename.text = "Plans".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::RenameFolder { name, .. } if name == "Plans")),
        "the rename is asked, not refused"
    );
    let item = browser_page(&app, 1.0).items.remove(0);
    assert!(item.can_edit);
    assert_eq!(item.owner, Owner::Me);
}

#[test]
fn trashing_a_folder_says_it_cannot_be_done_and_sends_nothing() {
    let mut app = browsing("markdown", "text/markdown");
    app.on(Event::DriveAction(DriveAnswer::Subfolders {
        parent: None,
        result: Ok(vec![folder(ACME, None, "Acme")]),
    }));
    requests(&mut app);
    app.drive.ui.browser.selected = vec![folder_row()];
    browser_intent(&mut app, BrowserIntent::TrashSelected);
    assert!(requests(&mut app).is_empty());
    assert!(matches!(
        app.drive.ui.browser.notice,
        Some(BrowserNotice::Failed {
            verb: NoticeVerb::TrashFolder,
            ..
        })
    ));
}

#[test]
fn a_press_that_trashes_some_keeps_the_way_back_and_counts_the_rest() {
    let mut app = browsing("markdown", "text/markdown");
    app.on(Event::DriveAction(DriveAnswer::Subfolders {
        parent: None,
        result: Ok(vec![folder(ACME, None, "Acme")]),
    }));
    requests(&mut app);
    let doc = RowRef(DOC.to_owned());
    app.drive.ui.browser.selected = vec![doc.clone(), folder_row()];
    browser_intent(&mut app, BrowserIntent::TrashSelected);
    let Some(DriveRequest::Trash { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("the document's trash was asked for");
    };
    assert!(matches!(
        &app.drive.ui.browser.notice,
        Some(BrowserNotice::Trashed { items, skipped: 1, .. }) if items == &[doc]
    ));
    app.on(Event::DriveAction(DriveAnswer::Trashed {
        ticket,
        id,
        result: Err(DriveProblem::Failed(DriveFailure::Forbidden)),
    }));
    assert!(
        matches!(
            app.drive.ui.browser.notice,
            Some(BrowserNotice::Failed {
                verb: NoticeVerb::Trash,
                ..
            })
        ),
        "with none sent, the failure is what is told"
    );
}

#[test]
fn shared_loads_and_is_refused_on_its_own_whatever_folders_were_read() {
    let mut app = browsing("markdown", "text/markdown");
    app.on(Event::DriveAction(DriveAnswer::Subfolders {
        parent: None,
        result: Ok(vec![folder(ACME, None, "Acme")]),
    }));
    browser_intent(&mut app, BrowserIntent::ShowShared);
    app.drive.actions.items.clear();
    assert_eq!(browser_page(&app, 1.0).read, DriveRead::Loading);
    app.drive.ui.browser.listing = false;
    app.drive
        .actions
        .faults
        .push(super::super::drive::actions::DriveFault {
            verb: super::super::drive::actions::DriveVerb::List,
            problem: DriveProblem::Failed(DriveFailure::Forbidden),
        });
    assert!(matches!(
        browser_page(&app, 1.0).read,
        DriveRead::Denied { .. }
    ));
}
