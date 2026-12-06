// Changes to the Drive: names checked, entries made, renamed, moved, copied
// and trashed, each drawn at once where it shows and put back when refused.

use systemprompt_ui_sections::drive::model::{Crumb, DriveScope, Target};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveIntent, DriveNoticeTitle, DriveProblem, DriveRequest, DriveSheet,
    Ticket,
};

use super::{Fake, at, read_of};

fn ticket_of(request: &DriveRequest) -> Ticket {
    match request {
        DriveRequest::CreateFolder { ticket, .. }
        | DriveRequest::CreateDocument { ticket, .. }
        | DriveRequest::Rename { ticket, .. }
        | DriveRequest::Move { ticket, .. }
        | DriveRequest::Copy { ticket, .. }
        | DriveRequest::Trash { ticket, .. }
        | DriveRequest::Restore { ticket, .. } => *ticket,
        other => panic!("{other:?} carries no ticket"),
    }
}

fn type_name(fake: &mut Fake, name: &str) {
    assert!(matches!(fake.state.sheet, DriveSheet::Name(_)));
    fake.state.naming.text = name.to_owned();
}

#[test]
fn a_name_is_checked_before_anything_is_asked() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskNewFolder);
    assert_eq!(fake.press(DriveIntent::SubmitName), Vec::new());
    let DriveSheet::Name(form) = &fake.state.sheet else {
        panic!("the form stays open");
    };
    assert_eq!(form.error, Some(DriveProblem::NameEmpty));
    type_name(&mut fake, "a/b");
    assert_eq!(fake.press(DriveIntent::SubmitName), Vec::new());
    type_name(&mut fake, " Reports ");
    let asked = fake.press(DriveIntent::SubmitName);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::CreateFolder { name, parent: None, .. }] if name == "Reports"
    ));
    assert!(!fake.state.sheet.is_open());
    let asked = fake.hear(DriveAnswer::Kept(ticket_of(&asked[0])));
    assert_eq!(asked, [read_of(None, "")]);
}

#[test]
fn a_rename_shows_at_once_and_is_put_back_when_refused() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskRename(at("notes")));
    type_name(&mut fake, "Journal.md");
    let asked = fake.press(DriveIntent::SubmitName);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Rename { target: Target::Document(id), name, .. }]
            if id == &at("notes") && name == "Journal.md"
    ));
    assert!(fake.names().contains(&"Journal.md".to_owned()));
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Edit(ticket_of(&asked[0])),
        problem: DriveProblem::Unreachable,
    });
    assert!(fake.names().contains(&"Notes.md".to_owned()));
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Changed)
    );
}

#[test]
fn an_unchanged_name_asks_nothing() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskRename(at("notes")));
    assert_eq!(fake.press(DriveIntent::SubmitName), Vec::new());
    assert!(!fake.state.sheet.is_open());
}

#[test]
fn a_kept_change_stays_drawn_until_the_next_read() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskTrash(at("notes")));
    let asked = fake.press(DriveIntent::ConfirmTrash);
    assert_eq!(fake.names(), ["Plans", "Brief.docx"]);
    fake.hear(DriveAnswer::Kept(ticket_of(&asked[0])));
    assert_eq!(fake.names(), ["Plans", "Brief.docx"]);
    assert_eq!(fake.state.optimism.len(), 1);
}

#[test]
fn a_trashed_document_can_be_put_back_and_a_folder_cannot() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskTrash(at("plans")));
    fake.press(DriveIntent::ConfirmTrash);
    assert!(fake.state.trashed.is_none());
    fake.press(DriveIntent::AskTrash(at("notes")));
    fake.press(DriveIntent::ConfirmTrash);
    assert_eq!(
        fake.state.trashed.as_ref().map(|t| t.name.as_str()),
        Some("Notes.md")
    );
    let asked = fake.press(DriveIntent::UndoTrash);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Restore { id, .. }] if id == &at("notes")
    ));
    assert!(fake.state.trashed.is_none());
}

#[test]
fn the_selection_is_trashed_after_one_confirmation() {
    let mut fake = Fake::read();
    assert_eq!(fake.press(DriveIntent::AskTrashSelected), Vec::new());
    assert!(!fake.state.sheet.is_open());
    fake.press(DriveIntent::Select(at("notes")));
    fake.press(DriveIntent::ToggleSelect(at("brief")));
    fake.press(DriveIntent::AskTrashSelected);
    let asked = fake.press(DriveIntent::ConfirmTrash);
    assert_eq!(asked.len(), 2);
    assert_eq!(fake.names(), ["Plans"]);
    assert!(!fake.state.is_selecting());
}

#[test]
fn a_move_reads_the_picker_folder_and_leaves_the_list_in_mine() {
    let mut fake = Fake::read();
    fake.state.scope = DriveScope::Mine;
    let asked = fake.press(DriveIntent::AskMove(at("notes")));
    assert_eq!(asked, [DriveRequest::Folders(None)]);
    fake.hear(DriveAnswer::Folders {
        parent: None,
        folders: vec![Crumb {
            id: at("plans"),
            name: "Plans".to_owned(),
        }],
    });
    let asked = fake.press(DriveIntent::PickerOpen(at("plans")));
    assert_eq!(asked, [DriveRequest::Folders(Some(at("plans")))]);
    let asked = fake.press(DriveIntent::PickerConfirm);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Move { to: Some(to), .. }] if to == &at("plans")
    ));
    assert_eq!(fake.names(), ["Plans", "Brief.docx"]);
}

#[test]
fn a_folder_is_never_moved_into_itself() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskMove(at("plans")));
    fake.hear(DriveAnswer::Folders {
        parent: None,
        folders: vec![Crumb {
            id: at("plans"),
            name: "Plans".to_owned(),
        }],
    });
    fake.press(DriveIntent::PickerOpen(at("plans")));
    assert_eq!(fake.press(DriveIntent::PickerConfirm), Vec::new());
    assert_eq!(
        fake.state.notice.map(|n| n.problem),
        Some(DriveProblem::IntoItself)
    );
}

#[test]
fn a_copy_is_named_for_its_original_and_folders_are_not_copied() {
    let mut fake = Fake::read();
    assert_eq!(fake.press(DriveIntent::AskCopy(at("plans"))), Vec::new());
    fake.press(DriveIntent::AskCopy(at("notes")));
    let asked = fake.press(DriveIntent::PickerConfirm);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Copy { name, to: None, .. }] if name == "Copy of Notes.md"
    ));
    assert_eq!(fake.names().len(), 3);
}

#[test]
fn an_upload_names_the_folder_shown_and_says_when_it_fails() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskCreate);
    let asked = fake.press(DriveIntent::Upload);
    assert_eq!(asked, [DriveRequest::Upload { parent: None }]);
    let ticket = fake.state.ticket();
    fake.hear(DriveAnswer::Uploading {
        ticket,
        name: "scan.pdf".to_owned(),
        total: 10,
    });
    assert!(fake.state.uploads.iter().any(|upload| !upload.is_settled()));
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Upload(Some(ticket)),
        problem: DriveProblem::FileUnread,
    });
    assert!(!fake.state.uploads.iter().any(|upload| !upload.is_settled()));
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Uploaded)
    );
    assert_eq!(
        fake.hear(DriveAnswer::Uploaded {
            ticket,
            entry: None
        }),
        Vec::new()
    );
}
