//! Each verb of the browser carried through its intent to the Drive client's
//! request and back: a rename in the row, trash with its undo, a move, what a
//! person's access offers, a refusal told in words, the owners named, Load
//! more, and the sync's presses.

use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_identifiers::{DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::{DriveListing, DrivePerson};
use systemprompt_ui_views::drive::browser::{
    Access, BrowserIntent, BrowserNotice, Editing, NoticeVerb, Owner, ROOT_ROW,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{browser_intent, browser_page};
use super::super::{Effect, Event, LiveApp};
use super::drive_browse::{folder, requests};
use super::drive_join::{DOC, browsing, listing};

const REFUSED: DriveProblem = DriveProblem::Failed(DriveFailure::Forbidden);
const OTHER_USER: &str = "3e4f5a6b-7c8d-4e9f-8a0b-2c3d4e5f6a7b";
const ACME: &str = "5e6f7a8b-0000-4000-8000-0000000000a1";

fn doc_row() -> RowRef {
    RowRef(DOC.to_owned())
}

fn doc_id() -> DocumentId {
    DocumentId::new(DOC)
}

fn listed_as(access: &str, owner: &str, cursor: Option<&str>) -> DriveListing {
    let mut listed = listing("markdown", "text/markdown");
    let mut value = serde_json::to_value(&listed.documents[0]).unwrap_or_else(|e| panic!("{e}"));
    value["my_access"] = access.into();
    value["owner_user_id"] = owner.into();
    listed.documents[0] = serde_json::from_value(value).unwrap_or_else(|e| panic!("{e}"));
    listed.next_cursor = cursor.map(str::to_owned);
    listed
}

fn relisted(app: &mut LiveApp, listed: DriveListing) {
    let generation = app.drive.actions.generation;
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation,
        result: Ok(listed),
    }));
}

fn told(app: &LiveApp) -> Option<&BrowserNotice> {
    app.drive.ui.browser.notice.as_ref()
}

#[test]
fn a_row_renames_in_place_and_a_refusal_puts_the_name_back_and_says_why() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Rename(doc_row()));
    assert_eq!(app.drive.ui.browser.editing, Editing::Rename(doc_row()));
    assert_eq!(app.drive.ui.browser.rename.text, "Plan.md");
    app.drive.ui.browser.rename.text = "Roadmap.md".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    assert_eq!(app.drive.ui.browser.editing, Editing::Idle);
    assert_eq!(browser_page(&app, 1.0).items[0].name, "Roadmap.md");
    let Some(DriveRequest::Rename { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a rename was asked for");
    };
    app.on(Event::DriveAction(DriveAnswer::Renamed {
        ticket,
        id,
        result: Err(REFUSED),
    }));
    assert_eq!(browser_page(&app, 1.0).items[0].name, "Plan.md");
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Failed { verb: NoticeVerb::Rename, cause }) if cause.contains("access")
    ));
}

#[test]
fn an_empty_name_keeps_the_field_open_and_asks_nothing() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Rename(doc_row()));
    app.drive.ui.browser.rename.text = "  ".to_owned();
    browser_intent(&mut app, BrowserIntent::SaveRename);
    assert_eq!(app.drive.ui.browser.editing, Editing::Rename(doc_row()));
    assert!(requests(&mut app).is_empty());
}

#[test]
fn trash_is_undone_by_one_press_and_a_refused_trash_is_told() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Trash(doc_row()));
    assert!(browser_page(&app, 1.0).items.is_empty(), "gone at once");
    let Some(DriveRequest::Trash { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a trash was asked for");
    };
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Trashed { items, .. }) if items == &[doc_row()]
    ));
    app.on(Event::DriveAction(DriveAnswer::Trashed {
        ticket,
        id,
        result: Ok(()),
    }));

    browser_intent(&mut app, BrowserIntent::UndoTrash);
    assert!(told(&app).is_none());
    let asked = requests(&mut app);
    assert!(
        asked
            .iter()
            .any(|r| matches!(r, DriveRequest::Untrash(id) if id == &doc_id()))
    );
    let document = listing("markdown", "text/markdown").documents.remove(0);
    app.on(Event::DriveAction(DriveAnswer::Untrashed {
        id: doc_id(),
        result: Ok(Box::new(document)),
    }));
    assert_eq!(browser_page(&app, 1.0).items.len(), 1, "back in the list");

    browser_intent(&mut app, BrowserIntent::Trash(doc_row()));
    let Some(DriveRequest::Trash { ticket, id, .. }) = requests(&mut app).pop() else {
        panic!("a trash was asked for");
    };
    app.on(Event::DriveAction(DriveAnswer::Trashed {
        ticket,
        id,
        result: Err(REFUSED),
    }));
    assert_eq!(browser_page(&app, 1.0).items.len(), 1, "put back");
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Failed {
            verb: NoticeVerb::Trash,
            ..
        })
    ));
}

#[test]
fn a_failed_restore_is_told() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Restore(doc_row()));
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::Untrash(_)))
    );
    app.on(Event::DriveAction(DriveAnswer::Untrashed {
        id: doc_id(),
        result: Err(REFUSED),
    }));
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Failed {
            verb: NoticeVerb::Restore,
            ..
        })
    ));
}

#[test]
fn a_move_goes_to_a_folder_or_the_root_and_a_refusal_is_told() {
    let mut app = browsing("markdown", "text/markdown");
    app.on(Event::DriveAction(DriveAnswer::Subfolders {
        parent: None,
        result: Ok(vec![folder(ACME, None, "Acme")]),
    }));
    browser_intent(&mut app, BrowserIntent::Move(doc_row()));
    let Editing::Move { folders, .. } = &app.drive.ui.browser.editing else {
        panic!("the move picker opens");
    };
    assert_eq!(folders[0].name, "Acme");
    let target = folders[0].id.clone();
    browser_intent(&mut app, BrowserIntent::MoveTo(target));
    let Some(DriveRequest::Move { ticket, id, to }) = requests(&mut app).pop() else {
        panic!("a move was asked for");
    };
    assert_eq!(to, Some(DocumentFolderId::new(ACME)));
    app.on(Event::DriveAction(DriveAnswer::Moved {
        ticket,
        id,
        result: Err(REFUSED),
    }));
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Failed {
            verb: NoticeVerb::Move,
            ..
        })
    ));
    browser_intent(&mut app, BrowserIntent::Move(doc_row()));
    browser_intent(&mut app, BrowserIntent::MoveTo(RowRef(ROOT_ROW.to_owned())));
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::Move { to: None, .. }))
    );
}

#[test]
fn a_row_offers_only_what_its_access_allows_and_a_forbidden_press_is_told() {
    let mut app = browsing("markdown", "text/markdown");
    for (access, rename, trash, label) in [
        ("view", false, false, Some(Access::View)),
        ("edit", true, false, Some(Access::Edit)),
        ("own", true, true, None),
    ] {
        relisted(&mut app, listed_as(access, OTHER_USER, None));
        let item = browser_page(&app, 1.0).items.remove(0);
        assert_eq!(item.can_edit, rename, "{access}");
        assert_eq!(item.can_trash, trash, "{access}");
        assert_eq!(item.access, label, "{access}");
    }
    relisted(&mut app, listed_as("edit", OTHER_USER, None));
    requests(&mut app);
    browser_intent(&mut app, BrowserIntent::Trash(doc_row()));
    assert!(requests(&mut app).is_empty(), "nothing is sent");
    assert!(matches!(
        told(&app),
        Some(BrowserNotice::Failed {
            verb: NoticeVerb::Trash,
            ..
        })
    ));
}

#[test]
fn an_owner_is_you_or_a_name_read_once_and_never_the_access_level() {
    let mut app = browsing("markdown", "text/markdown");
    assert_eq!(browser_page(&app, 1.0).items[0].owner, Owner::Me);
    relisted(&mut app, listed_as("view", OTHER_USER, None));
    assert_eq!(browser_page(&app, 1.0).items[0].owner, Owner::Unknown);
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(
        r,
        DriveRequest::Owners(users) if users.len() == 1 && users[0].as_str() == OTHER_USER
    )));
    let person: DrivePerson =
        serde_json::from_value(serde_json::json!({"user_id": OTHER_USER, "name": "Ana"}))
            .unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::DriveAction(DriveAnswer::OwnersNamed {
        result: Ok(vec![person]),
    }));
    assert_eq!(
        browser_page(&app, 1.0).items[0].owner,
        Owner::Person("Ana".to_owned())
    );
    relisted(&mut app, listed_as("view", OTHER_USER, None));
    assert!(
        requests(&mut app).is_empty(),
        "each owner is asked for once"
    );
}

#[test]
fn load_more_asks_for_the_next_page_and_the_sync_presses_reach_the_drive() {
    let mut app = browsing("markdown", "text/markdown");
    relisted(&mut app, listed_as("owner", OTHER_USER, Some("next")));
    assert!(browser_page(&app, 1.0).more);
    requests(&mut app);
    browser_intent(&mut app, BrowserIntent::LoadMore);
    assert!(requests(&mut app).iter().any(|r| matches!(
        r,
        DriveRequest::List { cursor: Some(c), .. } if c == "next"
    )));
    browser_intent(&mut app, BrowserIntent::ChooseSyncFolder);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::ChooseDriveFolder))
    );
    let before = app.drive.issues_open;
    browser_intent(&mut app, BrowserIntent::ToggleSyncIssues);
    assert_ne!(app.drive.issues_open, before);
    browser_intent(&mut app, BrowserIntent::RetrySync);
    assert!(app.take_effects().iter().any(|e| matches!(
        e,
        Effect::Drive(super::super::destinations::drive::DriveEffect::SyncNow)
    )));
}
