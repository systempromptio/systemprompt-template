// The open document: its body as its kind reads, comments, revisions.

use systemprompt_ui_sections::drive::model::{Access, Comment, DocKind, DriveOpened, Revision};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveBody, DriveIntent, DriveNoticeTitle, DrivePage, DriveProblem,
    DriveRequest, DriveSheet, Reader,
};

use super::{Fake, at, doc};

fn opened(id: &str) -> DriveOpened {
    DriveOpened {
        id: at(id),
        name: "Notes.md".to_owned(),
        kind: DocKind::Markdown,
        access: Access::Edit,
        path: None,
        head: at("r2"),
    }
}

pub(crate) fn comment(id: &str, resolved: bool) -> Comment {
    Comment {
        id: at(id),
        author: "Bea".to_owned(),
        body: "Looks right".to_owned(),
        at: None,
        resolved,
        reply: false,
        anchor: None,
        parent: None,
    }
}

pub(crate) fn reading() -> Fake {
    let mut fake = Fake::read();
    fake.press(DriveIntent::Open(at("notes")));
    fake.hear(DriveAnswer::Opened(Box::new(opened("notes"))));
    fake.hear(DriveAnswer::Comments {
        id: at("notes"),
        comments: vec![comment("c1", false), comment("c2", true)],
    });
    fake
}

#[test]
fn a_document_opens_its_page_and_asks_for_its_facts_and_body() {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::Open(at("brief")));
    assert_eq!(
        asked,
        [
            DriveRequest::Open(at("brief")),
            DriveRequest::Body {
                id: at("brief"),
                kind: DocKind::Word,
                revision: None,
            },
        ]
    );
    assert_eq!(fake.state.page, DrivePage::Document(at("brief")));
}

#[test]
fn a_kind_with_nothing_to_read_says_so_without_asking() {
    let mut fake = Fake::read();
    fake.state
        .entries
        .get_or_insert_with(Vec::new)
        .push(doc("pic", "Photo.png", DocKind::Image));
    let asked = fake.press(DriveIntent::Open(at("pic")));
    assert_eq!(asked, [DriveRequest::Open(at("pic"))]);
    assert_eq!(
        fake.state.reader.map(|r| r.body),
        Some(DriveBody::Unreadable)
    );
}

#[test]
fn an_answer_for_another_document_is_dropped() {
    let mut fake = reading();
    fake.hear(DriveAnswer::Body {
        id: at("brief"),
        body: DriveBody::Markdown("# Other".to_owned()),
    });
    assert_eq!(fake.state.reader.map(|r| r.body), Some(DriveBody::Loading));
}

#[test]
fn a_body_that_fails_states_why_and_retries() {
    let mut fake = reading();
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Body,
        problem: DriveProblem::NotText,
    });
    let body = fake.state.reader.as_ref().map(|r| r.body.clone());
    assert_eq!(body, Some(DriveBody::Failed(DriveProblem::NotText)));
    let asked = fake.press(DriveIntent::RetryBody);
    assert!(matches!(asked.as_slice(), [DriveRequest::Body { .. }]));
}

#[test]
fn a_comment_is_sent_once_and_the_thread_read_again() {
    let mut fake = reading();
    assert_eq!(fake.press(DriveIntent::SendComment), Vec::new());
    fake.state.commenting.text = " Ship it ".to_owned();
    let asked = fake.press(DriveIntent::SendComment);
    assert_eq!(
        asked,
        [DriveRequest::Comment {
            id: at("notes"),
            body: "Ship it".to_owned(),
            anchor: None,
        }]
    );
    assert_eq!(fake.press(DriveIntent::SendComment), Vec::new());
    let asked = fake.hear(DriveAnswer::Commented);
    assert_eq!(asked, [DriveRequest::Open(at("notes"))]);
    let reader = fake.state.reader.as_ref().expect("a reader");
    assert!(fake.state.commenting.text.is_empty() && !reader.sending);
}

#[test]
fn a_refused_comment_keeps_the_draft() {
    let mut fake = reading();
    fake.state.commenting.text = "Ship it".to_owned();
    fake.press(DriveIntent::SendComment);
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Comment,
        problem: DriveProblem::Unreachable,
    });
    assert_eq!(fake.state.commenting.text, "Ship it");
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Commented)
    );
}

#[test]
fn settling_a_comment_flips_it_at_once() {
    let mut fake = reading();
    assert_eq!(
        fake.state.reader.as_ref().map(Reader::open_comments),
        Some(1)
    );
    let asked = fake.press(DriveIntent::SettleComment(at("c1")));
    assert_eq!(
        asked,
        [DriveRequest::SettleComment {
            id: at("notes"),
            comment: at("c1"),
            reopen: false,
        }]
    );
    assert_eq!(
        fake.state.reader.as_ref().map(Reader::open_comments),
        Some(0)
    );
    let asked = fake.press(DriveIntent::SettleComment(at("c2")));
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::SettleComment { reopen: true, .. }]
    ));
}

#[test]
fn revisions_are_read_once_viewed_and_restored_from_the_head() {
    let mut fake = reading();
    let asked = fake.press(DriveIntent::ShowRevisions);
    assert_eq!(asked, [DriveRequest::Revisions(at("notes"))]);
    fake.hear(DriveAnswer::Revisions {
        id: at("notes"),
        revisions: vec![Revision {
            id: at("r1"),
            author: "Ada".to_owned(),
            message: None,
            at: None,
            by_agent: false,
        }],
    });
    fake.press(DriveIntent::CloseSheet);
    assert_eq!(fake.press(DriveIntent::ShowRevisions), Vec::new());
    let asked = fake.press(DriveIntent::ViewRevision(Some(at("r1"))));
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Body { revision: Some(r), .. }] if r == &at("r1")
    ));
    fake.press(DriveIntent::AskRestoreRevision(at("r1")));
    assert!(matches!(fake.state.sheet, DriveSheet::RestoreRevision(_)));
    let asked = fake.press(DriveIntent::ConfirmRestoreRevision);
    assert_eq!(
        asked,
        [DriveRequest::RestoreRevision {
            id: at("notes"),
            revision: at("r1"),
            head: Some(at("r2")),
        }]
    );
    let asked = fake.hear(DriveAnswer::RevisionRestored {
        id: at("notes"),
        proposed: true,
    });
    assert_eq!(asked.len(), 2);
    let reader = fake.state.reader.as_ref().expect("a reader");
    assert!(reader.restore_proposed && reader.viewing.is_none() && reader.revisions.is_none());
}
