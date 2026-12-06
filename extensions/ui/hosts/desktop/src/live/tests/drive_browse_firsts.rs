//! The browser for a person with nothing of their own yet (a first folder is
//! theirs to name), and what a press of Trash does with a folder in it.

use systemprompt_ui_screens::build::drive::DriveFailure;
use systemprompt_ui_sections::drive::DriveNoticeTitle;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::drive::browser::{BrowserIntent, BrowserNotice, Owner};

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{browser_intent, browser_page};
use super::super::{Event, LiveApp};
use super::drive_browse::{folder, requests, row, with_folder};
use super::drive_join::{DOC, browsing};

const ACME: &str = "5e6f7a8b-0000-4000-8000-0000000000a1";

fn newcomer() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    app.drive.actions.me = None;
    requests(&mut app);
    app
}

fn not_changed(app: &LiveApp) -> bool {
    let title = DriveNoticeTitle::Changed.words().text(Locale::En);
    matches!(
        browser_page(app, 1.0).notice,
        Some(BrowserNotice::Told { title: ref said, .. }) if said == title
    )
}

#[test]
fn a_first_folder_is_its_makers_to_name_and_move() {
    let mut app = newcomer();
    browser_intent(&mut app, BrowserIntent::NewFolder);
    app.on(Event::DriveAction(DriveAnswer::FolderCreated {
        result: Ok(folder(ACME, None, "Untitled folder")),
    }));
    requests(&mut app);
    app.drive.section.naming.text = "Plans".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::RenameFolder { name, .. } if name == "Plans")),
        "the rename is asked, not refused"
    );
    let item = browser_page(&app, 1.0).items.remove(0);
    assert_eq!(item.name, "Plans");
    assert!(item.can_edit);
    assert_eq!(item.owner, Owner::Me);
}

#[test]
fn trashing_a_folder_says_it_cannot_be_done_and_sends_nothing() {
    let mut app = with_folder();
    browser_intent(&mut app, BrowserIntent::ToggleSelect(row(ACME)));
    browser_intent(&mut app, BrowserIntent::TrashSelected);
    assert!(
        !requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::Trash { .. }))
    );
    assert!(not_changed(&app));
    assert_eq!(browser_page(&app, 1.0).items.len(), 2, "the folder stays");
}

#[test]
fn a_press_that_trashes_some_keeps_the_way_back_and_a_refusal_is_told() {
    let mut app = with_folder();
    browser_intent(&mut app, BrowserIntent::ToggleSelect(row(DOC)));
    browser_intent(&mut app, BrowserIntent::ToggleSelect(row(ACME)));
    browser_intent(&mut app, BrowserIntent::TrashSelected);
    let Some(DriveRequest::Trash { ticket, id, .. }) = requests(&mut app)
        .into_iter()
        .find(|r| matches!(r, DriveRequest::Trash { .. }))
    else {
        panic!("the document's trash was asked for");
    };
    assert!(matches!(
        browser_page(&app, 1.0).notice,
        Some(BrowserNotice::Trashed { ref items, .. }) if items == &[row(DOC)]
    ));
    app.on(Event::DriveAction(DriveAnswer::Trashed {
        ticket,
        id,
        result: Err(DriveProblem::Failed(DriveFailure::Forbidden)),
    }));
    assert!(not_changed(&app), "with none trashed, the failure is told");
    assert_eq!(browser_page(&app, 1.0).items.len(), 2);
}
