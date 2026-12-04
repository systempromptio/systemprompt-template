// What a change makes: a folder shows in the list as soon as it is made,
// so its name can be given where it stands; a document made is not put in
// the list (its host opens it) and a ticket is named by its number.

use systemprompt_ui_sections::drive::model::DocKind;
use systemprompt_ui_sections::drive::{DriveAnswer, DriveIntent, DriveRequest, DriveSheet};

use super::{Fake, at, doc, folder, read_of};

fn made(fake: &mut Fake, intent: DriveIntent, name: &str) -> DriveRequest {
    fake.press(intent);
    fake.state.naming.text = name.to_owned();
    let mut asked = fake.press(DriveIntent::SubmitName);
    asked.remove(0)
}

#[test]
fn a_folder_made_shows_at_once_and_its_name_can_be_given_in_place() {
    let mut fake = Fake::read();
    let asked = made(&mut fake, DriveIntent::AskNewFolder, "Untitled folder");
    let DriveRequest::CreateFolder { ticket, .. } = asked else {
        panic!("a folder is asked for: {asked:?}");
    };
    let reread = fake.hear(DriveAnswer::Created {
        ticket,
        entry: Box::new(folder("fresh", "Untitled folder")),
    });
    assert_eq!(reread, [read_of(None, "")]);
    assert!(fake.names().contains(&"Untitled folder".to_owned()));
    fake.press(DriveIntent::AskRename(at("fresh")));
    assert!(matches!(fake.state.sheet, DriveSheet::Name(_)));
    assert_eq!(fake.state.naming.text, "Untitled folder");
}

#[test]
fn a_document_made_is_left_to_the_read_and_its_ticket_has_a_number() {
    let mut fake = Fake::read();
    let asked = made(
        &mut fake,
        DriveIntent::AskNewDocument(DocKind::Sheet),
        "Budget",
    );
    let DriveRequest::CreateDocument { ticket, kind, .. } = asked else {
        panic!("a document is asked for: {asked:?}");
    };
    assert_eq!(kind, DocKind::Sheet);
    assert!(ticket.number() > 0);
    fake.hear(DriveAnswer::Created {
        ticket,
        entry: Box::new(doc("budget", "Budget", DocKind::Sheet)),
    });
    assert!(!fake.names().contains(&"Budget".to_owned()));
}
