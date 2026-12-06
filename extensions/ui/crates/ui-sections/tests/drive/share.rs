// Sharing a document: its access read, people found, grants, invites and
// links made and revoked one at a time.

use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::sharing::{Person, ShareState, Sharing};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveIntent, DriveProblem, DriveRequest, DriveSheet,
};

use super::{Fake, at};

fn sharing() -> Fake {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::AskShare(at("notes")));
    assert_eq!(asked, [DriveRequest::Access(at("notes"))]);
    fake.hear(DriveAnswer::Access {
        id: at("notes"),
        sharing: Box::new(Sharing::default()),
    });
    fake
}

fn share(fake: &mut Fake) -> &mut ShareState {
    match &mut fake.state.sheet {
        DriveSheet::Share(share) => share,
        other => panic!("Share is not open: {other:?}"),
    }
}

fn bea() -> Person {
    Person {
        id: at("u2"),
        name: "Bea".to_owned(),
        email: Some("bea@example.com".to_owned()),
        access: None,
    }
}

#[test]
fn people_are_found_for_what_is_typed_and_a_stale_answer_dropped() {
    let mut fake = sharing();
    fake.state.people.text = "be".to_owned();
    let asked = fake.press(DriveIntent::FindPeople);
    assert_eq!(
        asked,
        [DriveRequest::FindPeople {
            id: at("notes"),
            query: "be".to_owned(),
        }]
    );
    fake.hear(DriveAnswer::People {
        query: "b".to_owned(),
        found: vec![bea()],
    });
    assert_eq!(share(&mut fake).found, Vec::new());
    fake.hear(DriveAnswer::People {
        query: "be".to_owned(),
        found: vec![bea()],
    });
    assert_eq!(share(&mut fake).found.len(), 1);
}

#[test]
fn a_grant_goes_out_at_the_level_chosen_and_the_access_is_read_again() {
    let mut fake = sharing();
    fake.press(DriveIntent::SetLevel(Access::Edit));
    let asked = fake.press(DriveIntent::ShareWith(at("u2")));
    assert_eq!(
        asked,
        [DriveRequest::Share {
            id: at("notes"),
            person: at("u2"),
            level: Access::Edit,
        }]
    );
    assert_eq!(fake.press(DriveIntent::CreateLink), Vec::new());
    let asked = fake.hear(DriveAnswer::Shared);
    assert_eq!(asked, [DriveRequest::Access(at("notes"))]);
    assert!(!share(&mut fake).working);
}

#[test]
fn an_address_nobody_carries_is_invited() {
    let mut fake = sharing();
    assert_eq!(fake.press(DriveIntent::InviteTyped), Vec::new());
    fake.state.people.text = "cy@example.com".to_owned();
    let asked = fake.press(DriveIntent::InviteTyped);
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Invite { email, level: Access::View, .. }] if email == "cy@example.com"
    ));
}

#[test]
fn a_link_made_is_held_to_be_copied() {
    let mut fake = sharing();
    let asked = fake.press(DriveIntent::CreateLink);
    assert_eq!(asked, [DriveRequest::CreateLink(at("notes"))]);
    fake.hear(DriveAnswer::LinkMade("/d/abc".to_owned()));
    let asked = fake.press(DriveIntent::CopyMadeLink);
    assert_eq!(asked, [DriveRequest::CopyText("/d/abc".to_owned())]);
}

#[test]
fn a_refused_change_is_said_in_the_sheet() {
    let mut fake = sharing();
    fake.press(DriveIntent::Revoke(at("g1")));
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Share,
        problem: DriveProblem::Unreachable,
    });
    let share = share(&mut fake);
    assert_eq!(share.failed, Some(DriveProblem::Unreachable));
    assert!(!share.working);
    assert!(fake.state.notice.is_none());
}
